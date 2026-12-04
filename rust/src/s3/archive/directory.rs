use std::collections::BTreeMap;

use anyhow::{Context, Result, anyhow, ensure};
use bytes::Bytes;

use super::budget::{SourceByteBudget, SourcePlanningPermit};
use super::{SourceClient, SourceTail};

const EOCD_SIGNATURE: [u8; 4] = 0x0605_4b50_u32.to_le_bytes();
const ZIP64_LOCATOR_SIGNATURE: [u8; 4] = 0x0706_4b50_u32.to_le_bytes();
const ZIP64_EOCD_SIGNATURE: [u8; 4] = 0x0606_4b50_u32.to_le_bytes();
const CENTRAL_DIRECTORY_HEADER_SIGNATURE: [u8; 4] = 0x0201_4b50_u32.to_le_bytes();
const ZIP64_EXTRA_HEADER_ID: u16 = 0x0001;
const EOCD_LEN: u64 = 22;
const MAX_EOCD_COMMENT_LEN: u64 = u16::MAX as u64;
const ZIP64_LOCATOR_LEN: u64 = 20;
const ZIP64_EOCD_MIN_LEN: u64 = 56;
const MIN_CENTRAL_DIRECTORY_ENTRY_BYTES: u64 = 46;
const MAX_PARSER_DIRECTORY_BUFFER_BYTES: u64 = 20 * 1024 * 1024;
/// Chunk used for the initial suffix-range GET and EOCD probes. 512 KiB captures
/// EOCD + Central Directory + tail-placed `.shin/catalog.v1.json` in a single S3 GET
/// for archives up to ~3,000 files, and captures the entire archive for small zips.
const METADATA_SCAN_CHUNK_BYTES: usize = 512 * 1024;
const ENTRY_METADATA_ESTIMATE_BYTES: u64 = 512;
const DIRECTORY_ALLOCATION_FACTOR: u64 = 4;

const UNIX_VERSION_MADE_BY_HOST: u8 = 3;
const UNIX_FILE_TYPE_MASK: u32 = 0o170_000;
const UNIX_FILE_TYPE_REGULAR: u32 = 0o100_000;
const UNIX_FILE_TYPE_DIR: u32 = 0o040_000;

/// One parsed entry from a ZIP Central Directory, supporting both classic 32-bit
/// fields and ZIP64 extended information (`0x0001`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CentralDirectoryEntry {
    pub(crate) filename: String,
    pub(crate) compression_code: u16,
    pub(crate) general_purpose_flag: u16,
    pub(crate) crc32: u32,
    pub(crate) compressed_size: u64,
    pub(crate) uncompressed_size: u64,
    pub(crate) header_offset: u64,
    pub(crate) version_made_by: u16,
    pub(crate) external_file_attributes: u32,
}

impl CentralDirectoryEntry {
    /// Returns true when the entry carries Unix mode bits describing a symlink, FIFO,
    /// device node, or socket rather than a regular file or directory.
    pub(crate) fn is_unix_symlink_or_special(&self) -> bool {
        if ((self.version_made_by >> 8) as u8) != UNIX_VERSION_MADE_BY_HOST {
            return false;
        }
        let file_type = (self.external_file_attributes >> 16) & UNIX_FILE_TYPE_MASK;
        file_type != 0 && file_type != UNIX_FILE_TYPE_REGULAR && file_type != UNIX_FILE_TYPE_DIR
    }
}

pub(crate) struct PreparedZipDirectory {
    pub(crate) entries: Vec<CentralDirectoryEntry>,
    pub(crate) central_directory_start: u64,
    pub(crate) preloaded: BTreeMap<u64, Bytes>,
    pub(crate) _planning_permit: SourcePlanningPermit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ZipDirectoryInfo {
    central_directory_start: u64,
    central_directory_size: u64,
    entry_count: u64,
    comment_len: u64,
}

pub(crate) async fn prepare_zip_directory(
    source: std::sync::Arc<SourceClient>,
    chunk_size: usize,
    budget: std::sync::Arc<SourceByteBudget>,
    streaming_headroom_bytes: u64,
    tail: SourceTail,
) -> Result<PreparedZipDirectory> {
    ensure!(
        source.len() >= EOCD_LEN,
        "source ZIP is too short to contain an end-of-central-directory record"
    );

    let scan_chunk_size = metadata_scan_chunk_bytes(chunk_size);
    let mut preloaded = BTreeMap::new();
    let mut preloaded_bytes = 0_u64;
    if !tail.bytes.is_empty() {
        preloaded_bytes = tail.bytes.len() as u64;
        ensure!(
            preloaded_bytes <= budget.limit_bytes(),
            "ZIP end-record search exceeds the invocation-global source budget"
        );
        preloaded.insert(tail.start, tail.bytes);
    }
    let eocd_offset = locate_eocd(
        &source,
        scan_chunk_size,
        budget.limit_bytes(),
        &mut preloaded,
        &mut preloaded_bytes,
    )
    .await?;
    let info = read_directory_info(
        &source,
        scan_chunk_size,
        budget.limit_bytes(),
        eocd_offset,
        &mut preloaded,
        &mut preloaded_bytes,
    )
    .await?;

    let directory_end = info
        .central_directory_start
        .checked_add(info.central_directory_size)
        .ok_or_else(|| anyhow!("ZIP central-directory range overflowed"))?;
    let directory_gaps = uncovered_ranges(&preloaded, info.central_directory_start, directory_end);
    let gap_bytes = directory_gaps
        .iter()
        .try_fold(0_u64, |total, (start, end)| total.checked_add(end - start))
        .ok_or_else(|| anyhow!("ZIP central-directory range overflowed"))?;
    let resident_bytes = preloaded_bytes
        .checked_add(gap_bytes)
        .ok_or_else(|| anyhow!("ZIP planning memory estimate overflowed"))?;
    let planning_bytes = directory_memory_estimate(info, resident_bytes)?;
    let combined_bytes = planning_bytes
        .checked_add(streaming_headroom_bytes)
        .ok_or_else(|| anyhow!("ZIP planning and streaming memory estimate overflowed"))?;
    ensure!(
        combined_bytes <= budget.limit_bytes(),
        "source ZIP planning requires an estimated {planning_bytes} central-directory bytes plus {streaming_headroom_bytes} streaming bytes, exceeding the {}-byte invocation-global source budget",
        budget.limit_bytes()
    );
    let planning_permit = budget
        .reserve_planning(planning_bytes)
        .await
        .context("failed to reserve source budget for ZIP central-directory planning")?;
    for (start, end) in directory_gaps {
        let bytes = source
            .get_range(start, end - 1)
            .await
            .context("failed to read the ZIP central directory")?;
        preloaded.insert(start, bytes);
    }

    let directory_bytes =
        read_preloaded_span(&preloaded, info.central_directory_start, directory_end)
            .ok_or_else(|| anyhow!("ZIP central directory bytes were not completely loaded"))?;
    let entries = parse_central_directory(&directory_bytes, info.entry_count)
        .context("failed to read zip archive central directory")?;

    Ok(PreparedZipDirectory {
        entries,
        central_directory_start: info.central_directory_start,
        preloaded,
        _planning_permit: planning_permit,
    })
}

/// Parses a complete ZIP Central Directory buffer into `CentralDirectoryEntry` records.
pub(crate) fn parse_central_directory(
    bytes: &[u8],
    expected_entries: u64,
) -> Result<Vec<CentralDirectoryEntry>> {
    let capacity = usize::try_from(expected_entries)
        .ok()
        .and_then(|count| {
            let max_possible = bytes.len() / (MIN_CENTRAL_DIRECTORY_ENTRY_BYTES as usize);
            (count <= max_possible).then_some(count)
        })
        .ok_or_else(|| {
            anyhow!("ZIP central-directory entry count cannot fit in the declared directory size")
        })?;
    let mut entries = Vec::with_capacity(capacity);
    let mut pos = 0_usize;

    while pos < bytes.len() {
        ensure!(
            bytes.len() - pos >= MIN_CENTRAL_DIRECTORY_ENTRY_BYTES as usize,
            "truncated ZIP central-directory entry header"
        );
        ensure!(
            bytes[pos..pos + 4] == CENTRAL_DIRECTORY_HEADER_SIGNATURE,
            "invalid ZIP central-directory entry signature"
        );

        let version_made_by = u16_at(bytes, pos + 4)?;
        let general_purpose_flag = u16_at(bytes, pos + 8)?;
        let compression_code = u16_at(bytes, pos + 10)?;
        let crc32 = u32_at(bytes, pos + 16)?;
        let compressed_size_32 = u32_at(bytes, pos + 20)?;
        let uncompressed_size_32 = u32_at(bytes, pos + 24)?;
        let filename_len = u16_at(bytes, pos + 28)? as usize;
        let extra_len = u16_at(bytes, pos + 30)? as usize;
        let comment_len = u16_at(bytes, pos + 32)? as usize;
        let disk_number_start = u16_at(bytes, pos + 34)?;
        let external_file_attributes = u32_at(bytes, pos + 38)?;
        let header_offset_32 = u32_at(bytes, pos + 42)?;

        let name_start = pos + 46;
        let extra_start = name_start
            .checked_add(filename_len)
            .ok_or_else(|| anyhow!("ZIP central-directory filename length overflowed"))?;
        let comment_start = extra_start
            .checked_add(extra_len)
            .ok_or_else(|| anyhow!("ZIP central-directory extra field length overflowed"))?;
        let next_pos = comment_start
            .checked_add(comment_len)
            .ok_or_else(|| anyhow!("ZIP central-directory comment length overflowed"))?;
        ensure!(
            next_pos <= bytes.len(),
            "truncated ZIP central-directory variable fields"
        );

        let filename = std::str::from_utf8(&bytes[name_start..extra_start])
            .map_err(|err| anyhow!("invalid UTF-8 ZIP entry path: {err}"))?
            .to_owned();

        let (uncompressed_size, compressed_size, header_offset, disk_start) = resolve_zip64_fields(
            &bytes[extra_start..comment_start],
            uncompressed_size_32,
            compressed_size_32,
            header_offset_32,
            disk_number_start,
        )?;
        ensure!(
            disk_start == 0,
            "split ZIP central-directory entries are not supported"
        );

        entries.push(CentralDirectoryEntry {
            filename,
            compression_code,
            general_purpose_flag,
            crc32,
            compressed_size,
            uncompressed_size,
            header_offset,
            version_made_by,
            external_file_attributes,
        });
        pos = next_pos;
    }

    ensure!(
        entries.len() as u64 == expected_entries,
        "ZIP central-directory entry count {} does not match declared entry count {expected_entries}",
        entries.len()
    );

    Ok(entries)
}

fn resolve_zip64_fields(
    extra: &[u8],
    uncompressed_size_32: u32,
    compressed_size_32: u32,
    header_offset_32: u32,
    disk_number_start_16: u16,
) -> Result<(u64, u64, u64, u32)> {
    let need_uncompressed = uncompressed_size_32 == u32::MAX;
    let need_compressed = compressed_size_32 == u32::MAX;
    let need_offset = header_offset_32 == u32::MAX;
    let need_disk = disk_number_start_16 == u16::MAX;

    if !need_uncompressed && !need_compressed && !need_offset && !need_disk {
        return Ok((
            u64::from(uncompressed_size_32),
            u64::from(compressed_size_32),
            u64::from(header_offset_32),
            u32::from(disk_number_start_16),
        ));
    }

    let mut pos = 0_usize;
    while pos + 4 <= extra.len() {
        let header_id = u16_at(extra, pos)?;
        let data_size = u16_at(extra, pos + 2)? as usize;
        let data_start = pos + 4;
        let data_end = data_start
            .checked_add(data_size)
            .ok_or_else(|| anyhow!("ZIP extra field length overflowed"))?;
        ensure!(
            data_end <= extra.len(),
            "truncated ZIP extra field in central directory"
        );
        if header_id == ZIP64_EXTRA_HEADER_ID {
            let field = &extra[data_start..data_end];
            let mut cursor = 0_usize;
            let uncompressed_size = if need_uncompressed {
                let value =
                    u64_at(field, cursor).context("ZIP64 extra field missing uncompressed size")?;
                cursor += 8;
                value
            } else {
                u64::from(uncompressed_size_32)
            };
            let compressed_size = if need_compressed {
                let value =
                    u64_at(field, cursor).context("ZIP64 extra field missing compressed size")?;
                cursor += 8;
                value
            } else {
                u64::from(compressed_size_32)
            };
            let header_offset = if need_offset {
                let value = u64_at(field, cursor)
                    .context("ZIP64 extra field missing local header offset")?;
                cursor += 8;
                value
            } else {
                u64::from(header_offset_32)
            };
            let disk_start = if need_disk {
                u32_at(field, cursor).context("ZIP64 extra field missing disk start number")?
            } else {
                u32::from(disk_number_start_16)
            };
            return Ok((
                uncompressed_size,
                compressed_size,
                header_offset,
                disk_start,
            ));
        }
        pos = data_end;
    }

    Err(anyhow!(
        "ZIP entry contains ZIP64 sentinel fields without a ZIP64 extended information extra field"
    ))
}

/// Reads an already-preloaded contiguous byte span from `preloaded`, returning a zero-copy
/// `Bytes::slice` when one preloaded block covers it or stitching contiguous blocks. Returns
/// `None` if any byte in `start..end_exclusive` is not present in `preloaded`.
pub(crate) fn read_preloaded_span(
    preloaded: &BTreeMap<u64, Bytes>,
    start: u64,
    end_exclusive: u64,
) -> Option<Bytes> {
    if end_exclusive < start {
        return None;
    }
    if start == end_exclusive {
        return Some(Bytes::new());
    }
    if let Some((block_start, block)) = covering_block(preloaded, start) {
        let block_end = block_start.checked_add(block.len() as u64)?;
        if end_exclusive <= block_end {
            let rel_start = usize::try_from(start - block_start).ok()?;
            let rel_end = usize::try_from(end_exclusive - block_start).ok()?;
            return Some(block.slice(rel_start..rel_end));
        }
    }

    let len = usize::try_from(end_exclusive - start).ok()?;
    let mut out = Vec::with_capacity(len);
    let mut position = start;
    while position < end_exclusive {
        let (block_start, block) = covering_block(preloaded, position)?;
        let rel_start = usize::try_from(position - block_start).ok()?;
        let remaining = usize::try_from(end_exclusive - position).ok()?;
        let take = remaining.min(block.len().saturating_sub(rel_start));
        if take == 0 {
            return None;
        }
        out.extend_from_slice(&block[rel_start..rel_start + take]);
        position += take as u64;
    }
    Some(Bytes::from(out))
}

/// Size of the suffix the source metadata read fetches, and of every end-record probe.
pub(crate) fn metadata_scan_chunk_bytes(source_block_bytes: usize) -> usize {
    source_block_bytes.clamp(1, METADATA_SCAN_CHUNK_BYTES)
}

fn align_down(offset: u64, chunk_size: u64) -> u64 {
    let chunk_size = chunk_size.max(1);
    (offset / chunk_size) * chunk_size
}

fn covering_block(preloaded: &BTreeMap<u64, Bytes>, offset: u64) -> Option<(u64, &Bytes)> {
    let (&start, bytes) = preloaded.range(..=offset).next_back()?;
    let end = start.saturating_add(bytes.len() as u64);
    (offset < end).then_some((start, bytes))
}

/// The sub-ranges of `start..end` that no preloaded block covers, in order.
fn uncovered_ranges(preloaded: &BTreeMap<u64, Bytes>, start: u64, end: u64) -> Vec<(u64, u64)> {
    let mut gaps = Vec::new();
    let mut position = start;
    while position < end {
        if let Some(block_end) = covering_block(preloaded, position)
            .map(|(block_start, block)| block_start + block.len() as u64)
        {
            position = block_end;
            continue;
        }
        let gap_end = preloaded
            .range(position..)
            .next()
            .map_or(end, |(next_start, _)| (*next_start).min(end));
        gaps.push((position, gap_end));
        position = gap_end;
    }
    gaps
}

async fn locate_eocd(
    source: &std::sync::Arc<SourceClient>,
    chunk_size: usize,
    budget_limit: u64,
    preloaded: &mut BTreeMap<u64, Bytes>,
    preloaded_bytes: &mut u64,
) -> Result<u64> {
    let source_len = source.len();
    let search_start = source_len.saturating_sub(EOCD_LEN + MAX_EOCD_COMMENT_LEN);
    let latest_signature = source_len - EOCD_LEN;
    let mut scan_end = source_len;

    loop {
        let probe = scan_end.saturating_sub(1);
        let block_start = load_block_for_offset(
            source,
            chunk_size,
            budget_limit,
            probe,
            preloaded,
            preloaded_bytes,
        )
        .await?;
        let block = preloaded
            .get(&block_start)
            .ok_or_else(|| anyhow!("loaded ZIP metadata block was not retained"))?;
        let block_end = block_start
            .checked_add(block.len() as u64)
            .ok_or_else(|| anyhow!("ZIP metadata block range overflowed"))?;
        let candidate_start = block_start.max(search_start);
        let candidate_end = block_end.min(latest_signature.saturating_add(4));
        let overlap_end = source_len.min(candidate_end.saturating_add(3));
        let candidate = cached_span(
            source,
            chunk_size,
            budget_limit,
            candidate_start,
            overlap_end.saturating_sub(candidate_start),
            preloaded,
            preloaded_bytes,
        )
        .await?;

        for relative in (0..candidate.len().saturating_sub(3)).rev() {
            let absolute = candidate_start + relative as u64;
            if absolute > latest_signature || candidate[relative..relative + 4] != EOCD_SIGNATURE {
                continue;
            }
            let header = cached_span(
                source,
                chunk_size,
                budget_limit,
                absolute,
                EOCD_LEN,
                preloaded,
                preloaded_bytes,
            )
            .await?;
            let comment_len = u16_at(&header, 20)? as u64;
            if absolute
                .checked_add(EOCD_LEN)
                .and_then(|end| end.checked_add(comment_len))
                == Some(source_len)
            {
                return Ok(absolute);
            }
        }

        if block_start <= search_start || block_start == 0 {
            break;
        }
        scan_end = block_start;
    }

    Err(anyhow!(
        "unable to locate a bound ZIP end-of-central-directory record"
    ))
}

async fn read_directory_info(
    source: &std::sync::Arc<SourceClient>,
    chunk_size: usize,
    budget_limit: u64,
    eocd_offset: u64,
    preloaded: &mut BTreeMap<u64, Bytes>,
    preloaded_bytes: &mut u64,
) -> Result<ZipDirectoryInfo> {
    let eocd = cached_span(
        source,
        chunk_size,
        budget_limit,
        eocd_offset,
        EOCD_LEN,
        preloaded,
        preloaded_bytes,
    )
    .await?;
    ensure!(
        u32_at(&eocd, 0)?.to_le_bytes() == EOCD_SIGNATURE,
        "invalid ZIP EOCD signature"
    );
    let disk = u16_at(&eocd, 4)?;
    let directory_disk = u16_at(&eocd, 6)?;
    let entries_on_disk = u16_at(&eocd, 8)?;
    let entries = u16_at(&eocd, 10)?;
    let directory_size = u32_at(&eocd, 12)?;
    let directory_start = u32_at(&eocd, 16)?;
    let comment_len = u16_at(&eocd, 20)? as u64;

    ensure!(
        disk == 0 && directory_disk == 0,
        "split ZIP archives are not supported"
    );
    ensure!(
        entries_on_disk == entries,
        "split ZIP central-directory entry counts are not supported"
    );

    let locator_offset = eocd_offset.checked_sub(ZIP64_LOCATOR_LEN);
    let locator = match locator_offset {
        Some(offset) => {
            let bytes = cached_span(
                source,
                chunk_size,
                budget_limit,
                offset,
                ZIP64_LOCATOR_LEN,
                preloaded,
                preloaded_bytes,
            )
            .await?;
            (bytes[..4] == ZIP64_LOCATOR_SIGNATURE).then_some((offset, bytes))
        }
        None => None,
    };

    let (info, boundary) = if let Some((locator_offset, locator)) = locator {
        ensure!(
            u32_at(&locator, 4)? == 0,
            "split ZIP64 archives are not supported"
        );
        ensure!(
            u32_at(&locator, 16)? == 1,
            "split ZIP64 archives are not supported"
        );
        let zip64_offset = u64_at(&locator, 8)?;
        let record = cached_span(
            source,
            chunk_size,
            budget_limit,
            zip64_offset,
            ZIP64_EOCD_MIN_LEN,
            preloaded,
            preloaded_bytes,
        )
        .await?;
        ensure!(
            record[..4] == ZIP64_EOCD_SIGNATURE,
            "invalid ZIP64 end-of-central-directory signature"
        );
        let record_size = u64_at(&record, 4)?;
        ensure!(
            record_size >= 44,
            "ZIP64 end-of-central-directory record is shorter than its fixed fields"
        );
        let record_end = zip64_offset
            .checked_add(12)
            .and_then(|offset| offset.checked_add(record_size))
            .ok_or_else(|| anyhow!("ZIP64 end-of-central-directory range overflowed"))?;
        ensure!(
            record_end == locator_offset,
            "ZIP64 end-of-central-directory record is not bound to its locator"
        );
        ensure!(
            u32_at(&record, 16)? == 0 && u32_at(&record, 20)? == 0,
            "split ZIP64 archives are not supported"
        );
        let zip64_entries_on_disk = u64_at(&record, 24)?;
        let zip64_entries = u64_at(&record, 32)?;
        let zip64_directory_size = u64_at(&record, 40)?;
        let zip64_directory_start = u64_at(&record, 48)?;
        ensure!(
            zip64_entries_on_disk == zip64_entries,
            "split ZIP64 central-directory entry counts are not supported"
        );
        ensure!(
            compatible_u16(entries, zip64_entries)
                && compatible_u32(directory_size, zip64_directory_size)
                && compatible_u32(directory_start, zip64_directory_start),
            "legacy and ZIP64 central-directory records disagree"
        );
        (
            ZipDirectoryInfo {
                central_directory_start: zip64_directory_start,
                central_directory_size: zip64_directory_size,
                entry_count: zip64_entries,
                comment_len,
            },
            zip64_offset,
        )
    } else {
        ensure!(
            entries != u16::MAX && directory_size != u32::MAX && directory_start != u32::MAX,
            "ZIP64 sentinel fields require a ZIP64 end-of-central-directory locator"
        );
        (
            ZipDirectoryInfo {
                central_directory_start: directory_start as u64,
                central_directory_size: directory_size as u64,
                entry_count: entries as u64,
                comment_len,
            },
            eocd_offset,
        )
    };

    validate_directory_info(info, boundary, source.len())?;
    Ok(info)
}

fn validate_directory_info(info: ZipDirectoryInfo, boundary: u64, source_len: u64) -> Result<()> {
    let directory_end = info
        .central_directory_start
        .checked_add(info.central_directory_size)
        .ok_or_else(|| anyhow!("ZIP central-directory range overflowed"))?;
    ensure!(
        directory_end == boundary && directory_end <= source_len,
        "ZIP central directory is not bound to its end record"
    );
    let minimum_size = info
        .entry_count
        .checked_mul(MIN_CENTRAL_DIRECTORY_ENTRY_BYTES)
        .ok_or_else(|| anyhow!("ZIP central-directory entry count overflowed"))?;
    ensure!(
        minimum_size <= info.central_directory_size,
        "ZIP central-directory entry count cannot fit in the declared directory size"
    );
    Ok(())
}

fn directory_memory_estimate(info: ZipDirectoryInfo, preloaded_bytes: u64) -> Result<u64> {
    let parser_buffer = info
        .central_directory_start
        .min(MAX_PARSER_DIRECTORY_BUFFER_BYTES);
    let decoded_directory = info
        .central_directory_size
        .checked_mul(DIRECTORY_ALLOCATION_FACTOR)
        .ok_or_else(|| anyhow!("ZIP central-directory memory estimate overflowed"))?;
    let entry_metadata = info
        .entry_count
        .checked_mul(ENTRY_METADATA_ESTIMATE_BYTES)
        .ok_or_else(|| anyhow!("ZIP entry metadata estimate overflowed"))?;
    let comment = info
        .comment_len
        .checked_mul(2)
        .ok_or_else(|| anyhow!("ZIP comment memory estimate overflowed"))?;

    [
        preloaded_bytes,
        parser_buffer,
        decoded_directory,
        entry_metadata,
        comment,
    ]
    .into_iter()
    .try_fold(0_u64, |total, value| {
        total
            .checked_add(value)
            .ok_or_else(|| anyhow!("ZIP planning memory estimate overflowed"))
    })
}

async fn cached_span(
    source: &std::sync::Arc<SourceClient>,
    chunk_size: usize,
    budget_limit: u64,
    start: u64,
    len: u64,
    preloaded: &mut BTreeMap<u64, Bytes>,
    preloaded_bytes: &mut u64,
) -> Result<Vec<u8>> {
    let end = start
        .checked_add(len)
        .ok_or_else(|| anyhow!("ZIP metadata range overflowed"))?;
    ensure!(
        end <= source.len(),
        "ZIP metadata range extends beyond the source object"
    );
    let mut output = Vec::with_capacity(
        usize::try_from(len).context("ZIP metadata range does not fit in memory")?,
    );
    let mut position = start;
    while position < end {
        let block_start = load_block_for_offset(
            source,
            chunk_size,
            budget_limit,
            position,
            preloaded,
            preloaded_bytes,
        )
        .await?;
        let block = preloaded
            .get(&block_start)
            .ok_or_else(|| anyhow!("loaded ZIP metadata block was not retained"))?;
        let relative = usize::try_from(position - block_start)
            .context("ZIP metadata block offset does not fit in memory")?;
        let remaining = usize::try_from(end - position)
            .context("ZIP metadata remaining length does not fit in memory")?;
        let take = remaining.min(block.len().saturating_sub(relative));
        ensure!(take > 0, "preloaded ZIP metadata block made no progress");
        output.extend_from_slice(&block[relative..relative + take]);
        position += take as u64;
    }
    Ok(output)
}

async fn load_block_for_offset(
    source: &std::sync::Arc<SourceClient>,
    chunk_size: usize,
    budget_limit: u64,
    offset: u64,
    preloaded: &mut BTreeMap<u64, Bytes>,
    preloaded_bytes: &mut u64,
) -> Result<u64> {
    ensure!(
        offset < source.len(),
        "ZIP metadata offset is outside the source object"
    );
    if let Some((start, _)) = covering_block(preloaded, offset) {
        return Ok(start);
    }
    let chunk_size = chunk_size.max(1) as u64;
    let start = align_down(offset, chunk_size);
    // Stop before the next cached block (the source tail, for instance) rather than
    // fetching its bytes a second time.
    let end_exclusive = source.len().min(start.saturating_add(chunk_size)).min(
        preloaded
            .range(offset..)
            .next()
            .map_or(u64::MAX, |(next_start, _)| *next_start),
    );
    let end = end_exclusive - 1;
    let len = end_exclusive - start;
    let projected = preloaded_bytes
        .checked_add(len)
        .ok_or_else(|| anyhow!("preloaded ZIP metadata size overflowed"))?;
    ensure!(
        projected <= budget_limit,
        "ZIP end-record search exceeds the invocation-global source budget"
    );
    let bytes = source
        .get_range(start, end)
        .await
        .context("failed to read ZIP directory metadata")?;
    *preloaded_bytes = projected;
    preloaded.insert(start, bytes);
    Ok(start)
}

fn compatible_u16(legacy: u16, extended: u64) -> bool {
    legacy == u16::MAX || legacy as u64 == extended
}

fn compatible_u32(legacy: u32, extended: u64) -> bool {
    legacy == u32::MAX || legacy as u64 == extended
}

fn field_at<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N]> {
    let end = offset
        .checked_add(N)
        .ok_or_else(|| anyhow!("ZIP metadata field offset overflowed"))?;
    bytes
        .get(offset..end)
        .ok_or_else(|| anyhow!("ZIP metadata field extends beyond the available bytes"))?
        .try_into()
        .map_err(|_| anyhow!("ZIP metadata field has an invalid length"))
}

fn u16_at(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(field_at(bytes, offset)?))
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(field_at(bytes, offset)?))
}

fn u64_at(bytes: &[u8], offset: usize) -> Result<u64> {
    Ok(u64::from_le_bytes(field_at(bytes, offset)?))
}

/// Parses a complete ZIP archive buffer in memory (for unit tests and benchmarks).
#[cfg(test)]
pub(crate) fn parse_zip_directory_from_slice(bytes: &[u8]) -> Result<Vec<CentralDirectoryEntry>> {
    ensure!(
        bytes.len() as u64 >= EOCD_LEN,
        "source ZIP is too short to contain an end-of-central-directory record"
    );
    let source_len = bytes.len() as u64;
    let search_start = source_len.saturating_sub(EOCD_LEN + MAX_EOCD_COMMENT_LEN) as usize;
    let latest_signature = (source_len - EOCD_LEN) as usize;
    let eocd_offset = (search_start..=latest_signature)
        .rev()
        .find(|&pos| {
            bytes[pos..pos + 4] == EOCD_SIGNATURE
                && u16_at(bytes, pos + 20).ok().and_then(|comment| {
                    (pos as u64)
                        .checked_add(EOCD_LEN)
                        .and_then(|end| end.checked_add(comment as u64))
                }) == Some(source_len)
        })
        .ok_or_else(|| anyhow!("unable to locate a bound ZIP end-of-central-directory record"))?;
    let entries = u16_at(bytes, eocd_offset + 10)?;
    let directory_size = u32_at(bytes, eocd_offset + 12)?;
    let directory_start = u32_at(bytes, eocd_offset + 16)?;
    let (cd_start, cd_size, entry_count, boundary) = if eocd_offset >= ZIP64_LOCATOR_LEN as usize
        && bytes
            [eocd_offset - ZIP64_LOCATOR_LEN as usize..eocd_offset - ZIP64_LOCATOR_LEN as usize + 4]
            == ZIP64_LOCATOR_SIGNATURE
    {
        let locator_offset = eocd_offset - ZIP64_LOCATOR_LEN as usize;
        let zip64_offset = u64_at(bytes, locator_offset + 8)? as usize;
        ensure!(
            bytes.get(zip64_offset..zip64_offset + 4) == Some(&ZIP64_EOCD_SIGNATURE),
            "invalid ZIP64 end-of-central-directory signature"
        );
        let z_entries = u64_at(bytes, zip64_offset + 32)?;
        let z_size = u64_at(bytes, zip64_offset + 40)?;
        let z_start = u64_at(bytes, zip64_offset + 48)?;
        (z_start, z_size, z_entries, zip64_offset as u64)
    } else {
        (
            directory_start as u64,
            directory_size as u64,
            entries as u64,
            eocd_offset as u64,
        )
    };
    let info = ZipDirectoryInfo {
        central_directory_start: cd_start,
        central_directory_size: cd_size,
        entry_count,
        comment_len: 0,
    };
    validate_directory_info(info, boundary, source_len)?;
    let cd_end = (cd_start + cd_size) as usize;
    parse_central_directory(&bytes[cd_start as usize..cd_end], entry_count)
}

#[cfg(test)]
mod tests {
    use super::{
        ZipDirectoryInfo, directory_memory_estimate, parse_zip_directory_from_slice, u16_at,
        u32_at, u64_at, validate_directory_info,
    };

    #[test]
    fn fixed_width_metadata_reads_reject_truncated_fields() {
        assert!(u16_at(&[0], 0).is_err());
        assert!(u32_at(&[0; 4], 1).is_err());
        assert!(u64_at(&[0; 7], 0).is_err());
        assert!(u16_at(&[0; 2], usize::MAX).is_err());
    }

    #[test]
    fn central_directory_count_must_fit_the_declared_span() {
        let info = ZipDirectoryInfo {
            central_directory_start: 10,
            central_directory_size: 46,
            entry_count: 2,
            comment_len: 0,
        };

        assert!(validate_directory_info(info, 56, 78).is_err());
    }

    #[test]
    fn directory_memory_estimate_is_checked_and_conservative() {
        let info = ZipDirectoryInfo {
            central_directory_start: 1_000,
            central_directory_size: 100,
            entry_count: 2,
            comment_len: 10,
        };

        assert_eq!(directory_memory_estimate(info, 200).unwrap(), 2_644);
        assert!(
            directory_memory_estimate(
                ZipDirectoryInfo {
                    central_directory_size: u64::MAX,
                    ..info
                },
                0,
            )
            .is_err()
        );
    }

    #[test]
    fn hostile_zip64_entry_count_is_rejected_before_allocation() {
        let declared_entries = 1_u64 << 40;
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x0606_4b50_u32.to_le_bytes());
        bytes.extend_from_slice(&44_u64.to_le_bytes());
        bytes.extend_from_slice(&45_u16.to_le_bytes());
        bytes.extend_from_slice(&45_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&declared_entries.to_le_bytes());
        bytes.extend_from_slice(&declared_entries.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&0x0706_4b50_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&u16::MAX.to_le_bytes());
        bytes.extend_from_slice(&u16::MAX.to_le_bytes());
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());

        let error =
            parse_zip_directory_from_slice(&bytes).expect_err("hostile entry count must fail");

        assert!(error.to_string().contains("entry count"));
    }
}
