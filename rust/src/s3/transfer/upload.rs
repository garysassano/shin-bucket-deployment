use std::collections::{BTreeMap, HashMap};
use std::mem::DropGuard;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use bytes::{BufMut, Bytes};
use crc32fast::Hasher as Crc32Hasher;
use futures_util::stream::{self, StreamExt};
use md5::{Digest as Md5Digest, Md5};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::{AcquireError, OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinSet;
use tokio::time::Instant;

use crate::aws::s3::{PutObjectInput, PutObjectOutput, crc32_to_base64, md5_hex_to_base64};
use crate::aws::{AwsError, HttpBody, S3Client};
use crate::deadline::TaskDrainBudget;
use crate::deployment::{DeploymentRequest, PutObjectRetryOptions, SourceArchive};
use crate::diagnostics::{DeploymentStats, SourceFetchPhase, TransferFetchStats};
use crate::replace::MarkerReplacements;
use crate::state::AppState;
use crate::util::{MAX_DIAGNOSTIC_VALUE_BYTES, finalize_digest, sanitize_diagnostic};

use super::super::archive::block_store::{
    SourceAttemptSnapshot, SourceBlockOptions, SourceBlockStore,
};
use super::super::archive::budget::SourceByteBudget;
use super::super::archive::entry::{
    MarkerBodyContext, SMALL_ENTRY_SYNC_DECODE_MAX_BYTES, UploadBodyState,
    decode_small_zip_entry_sync, marker_zip_entry_body, plan_marker_zip_entry_spooled,
    validate_zip_entry_output, validate_zip_entry_size_not_exceeded, zip_entry_body,
    zip_entry_reader,
};
use super::super::content_type::resolved_content_type;
use super::super::destination::{
    DestinationObject, DestinationWritePrecondition, destination_md5_and_size_match,
    destination_write_precondition, normalize_etag,
};
use super::super::planner::ZipEntryPlan;
use super::super::retry::RetryCoordinator;
use super::super::{
    S3_SINGLE_PUT_LIMIT, ZIP_ENTRY_READ_CHUNK_BYTES, source_window_bytes_for_archive,
};
use super::TransferExecution;
use super::diagnostics::{
    WriteDiagnostics, is_conditional_write_conflict, is_retryable_conditional_write_conflict,
    is_retryable_write_error, log_put_diagnostics, log_source_diagnostics,
    wait_for_write_retry_before_deadline, write_error_code, write_error_message,
};
use super::scheduler::TransferScheduler;

#[cfg(feature = "bench-internals")]
#[allow(dead_code)] // used only by the dev library's transfer benchmark
pub(crate) mod bench;

/// Marker-free ZIP entries at or above this size are uploaded with deterministic parallel
/// 8 MiB multipart uploads so large binaries saturate the Lambda network interface instead
/// of serializing on a single HTTP connection.
const MULTIPART_THRESHOLD_BYTES: u64 = 32 * 1024 * 1024;
const MULTIPART_PART_BYTES: usize = 8 * 1024 * 1024;
const MULTIPART_PART_CONCURRENCY: usize = 8;
/// Share of the Lambda memory that multipart part buffers may occupy across all entries.
const MULTIPART_MEMORY_DIVISOR: u64 = 8;
const MULTIPART_CONTENT_MD5_METADATA_KEY: &str = "shin-content-md5";

pub(super) enum UploadPayload {
    /// A fully materialized body. Produced by the synchronous small-entry fast path, by
    /// the comparison pass when a small entry was spooled, and by tests.
    Bytes {
        bytes: Bytes,
        body_state: Arc<UploadBodyState>,
    },
    ZipEntry {
        store: Arc<SourceBlockStore>,
        plan: std::sync::Arc<ZipEntryPlan>,
        content_length: u64,
        body_state: Arc<UploadBodyState>,
        body_attempts: Arc<AtomicUsize>,
        marker_replacements: Option<Arc<MarkerReplacements>>,
        deployment_stats: Option<Arc<DeploymentStats>>,
    },
}

impl UploadPayload {
    #[cfg(test)]
    pub(super) fn from_bytes(bytes: Vec<u8>) -> Self {
        let body_state = Arc::new(UploadBodyState::default());
        Self::Bytes {
            bytes: Bytes::from(bytes),
            body_state,
        }
    }

    fn from_spooled_bytes(bytes: Bytes, detailed_failure_diagnostics: bool) -> Self {
        Self::Bytes {
            bytes,
            body_state: Arc::new(UploadBodyState::new(detailed_failure_diagnostics)),
        }
    }

    fn from_zip_entry(
        store: Arc<SourceBlockStore>,
        plan: ZipEntryPlan,
        content_length: u64,
        stats: &Arc<DeploymentStats>,
        detailed_failure_diagnostics: bool,
    ) -> Self {
        let body_state = Arc::new(UploadBodyState::new(detailed_failure_diagnostics));
        // Pre-populate the authenticated catalog MD5 so streaming uploads can send
        // upfront `Content-MD5` and reconcile early conditional conflicts (412) even
        // if S3 rejects on headers before the stream completes.
        if let Some(integrity) = &plan.trusted_integrity {
            body_state.record_etag_md5(integrity.md5.clone());
        }
        Self::ZipEntry {
            store,
            plan: std::sync::Arc::new(plan),
            content_length,
            body_state,
            body_attempts: Arc::new(AtomicUsize::new(0)),
            marker_replacements: None,
            deployment_stats: Some(Arc::clone(stats)),
        }
    }

    fn from_marker_zip_entry(
        store: Arc<SourceBlockStore>,
        plan: ZipEntryPlan,
        content_length: u64,
        marker_replacements: Arc<MarkerReplacements>,
        deployment_stats: Arc<DeploymentStats>,
        detailed_failure_diagnostics: bool,
    ) -> Self {
        Self::ZipEntry {
            store,
            plan: std::sync::Arc::new(plan),
            content_length,
            body_state: Arc::new(UploadBodyState::new(detailed_failure_diagnostics)),
            body_attempts: Arc::new(AtomicUsize::new(0)),
            marker_replacements: Some(marker_replacements),
            deployment_stats: Some(deployment_stats),
        }
    }

    fn content_length(&self) -> u64 {
        match self {
            UploadPayload::Bytes { bytes, .. } => u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            UploadPayload::ZipEntry { content_length, .. } => *content_length,
        }
    }

    fn marker_free_crc32(&self) -> Option<u32> {
        match self {
            Self::ZipEntry {
                plan,
                marker_replacements: None,
                ..
            } => Some(plan.crc32),
            _ => None,
        }
    }

    pub(super) fn body_state(&self) -> &UploadBodyState {
        match self {
            UploadPayload::Bytes { body_state, .. }
            | UploadPayload::ZipEntry { body_state, .. } => body_state,
        }
    }

    pub(super) fn source_attempt_snapshot(&self) -> Option<SourceAttemptSnapshot> {
        match self {
            UploadPayload::Bytes { .. } => None,
            UploadPayload::ZipEntry { store, .. } => Some(store.attempt_snapshot()),
        }
    }

    fn reset_attempt_diagnostics(&self) {
        self.body_state().reset_attempt_diagnostics();
    }
}

struct PreparedUploadPayload {
    payload: UploadPayload,
    etag: Option<String>,
    /// The payload already holds the decoded bytes, so the upload will not read the
    /// archive again.
    spooled: bool,
    /// This payload is a marker entry whose replaced output was retained during the
    /// comparison pass. `markerReplacement.spooledUploads` counts these, but only once
    /// the caller commits to uploading: an entry skipped by a matching destination ETag
    /// materialized a spool yet issued no PutObject, so the counter must not fire here.
    marker_spooled: bool,
}

pub(super) struct PutContext<'a> {
    pub(super) destination_s3: &'a S3Client,
    pub(super) destination_bucket: &'a str,
    pub(super) retry: &'a PutObjectRetryOptions,
    pub(super) retry_coordinator: &'a RetryCoordinator,
    pub(super) diagnostics: &'a WriteDiagnostics,
    pub(super) stats: &'a DeploymentStats,
    pub(super) work_deadline: Instant,
}

/// Bounds multipart part buffers for the whole deployment.
///
/// The transfer scheduler admits up to `maxConcurrency` entries, and every large entry
/// buffers complete parts, so an unbounded product would exceed the Lambda memory.
///
/// Entries queue for a slot in source order, before their tasks start. The source window
/// also fills in that order, so the earliest unfinished entry always has a slot and can
/// release the blocks that later entries wait for. Taking slots from the running tasks, or
/// sharing individual part buffers, could leave a later entry holding what the earlier one
/// needs.
#[derive(Clone)]
pub(super) struct MultipartLimits {
    entries: Arc<Semaphore>,
    parts_per_entry: usize,
}

impl MultipartLimits {
    pub(super) fn new(available_memory_mb: u64) -> Self {
        let (entries, parts_per_entry) = multipart_buffer_limits(available_memory_mb);
        Self {
            entries: Arc::new(Semaphore::new(entries)),
            parts_per_entry,
        }
    }

    /// Joins the queue for an entry slot now; the returned future resolves on its turn.
    pub(super) async fn queue_entry(&self) -> MultipartEntrySlot {
        let mut slot: MultipartEntrySlot = Box::pin(Arc::clone(&self.entries).acquire_owned());
        // Tokio serves semaphore waiters in the order in which they were first polled.
        match futures_util::poll!(&mut slot) {
            Poll::Ready(permit) => Box::pin(std::future::ready(permit)),
            Poll::Pending => slot,
        }
    }
}

pub(super) type MultipartEntrySlot =
    Pin<Box<dyn Future<Output = Result<OwnedSemaphorePermit, AcquireError>> + Send>>;

/// Returns `(concurrent large entries, buffered parts per entry)`.
fn multipart_buffer_limits(available_memory_mb: u64) -> (usize, usize) {
    let budget_bytes = available_memory_mb.saturating_mul(1024 * 1024) / MULTIPART_MEMORY_DIVISOR;
    let parts = usize::try_from(budget_bytes / MULTIPART_PART_BYTES as u64)
        .unwrap_or(usize::MAX)
        .max(1);
    (
        (parts / MULTIPART_PART_CONCURRENCY).max(1),
        parts.min(MULTIPART_PART_CONCURRENCY),
    )
}

pub(in crate::s3) async fn upload_zip_entries(
    state: &AppState,
    archives: &[SourceArchive],
    request: &DeploymentRequest,
    zip_plans: BTreeMap<usize, Vec<ZipEntryPlan>>,
    destination_objects: &HashMap<String, DestinationObject>,
    source_budget: Arc<SourceByteBudget>,
    execution: TransferExecution,
) -> Result<()> {
    let TransferExecution { stats, deadlines } = execution;
    let put_diagnostics = Arc::new(WriteDiagnostics::new(state.detailed_failure_diagnostics));
    let put_retry_coordinator = Arc::new(RetryCoordinator::new());
    let mut archive_diagnostics_sources = Vec::new();
    let mut block_stores = Vec::new();
    let mut scheduler = TransferScheduler::new(
        request.runtime.max_parallel_transfers,
        Arc::clone(&stats),
        deadlines,
    );
    let task_drain_budget = scheduler.task_drain_budget();
    let spool_limit_bytes = comparison_spool_limit_bytes(request.runtime.max_parallel_transfers);
    let abandoned = Arc::new(AbandonedUploads::default());
    let multipart_limits = MultipartLimits::new(request.runtime.available_memory_mb);
    tracing::info!(
        source_global_budget_bytes = source_budget.limit_bytes(),
        comparison_spool_limit_bytes = spool_limit_bytes,
        "configured invocation-global source byte budget"
    );

    let transfer_result = async {
        for (archive_index, plans) in zip_plans {
            let source = archives[archive_index].source.clone();
            let preloaded_tail = archives[archive_index].tail.as_ref();
            archive_diagnostics_sources.push((archive_index, source.clone()));
            let Some(source_index) = plans.first().map(|plan| plan.source_index) else {
                continue;
            };
            debug_assert!(plans.iter().all(|plan| plan.source_index == source_index));
            let has_source_markers = !request.source_markers[source_index].is_empty();
            let mut plans = plans
                .into_iter()
                .filter(|plan| {
                    !catalog_skips_zip_entry(
                        plan,
                        has_source_markers,
                        destination_objects.get(&plan.relative_key),
                        &stats,
                    )
                })
                .collect::<Vec<_>>();
            if plans.is_empty() {
                continue;
            }
            let marker_replacements =
                compile_marker_replacements(&request.source_markers[source_index])?;
            let source_window_bytes =
                source_window_bytes_for_archive(&request.runtime, source.len(), plans.len());
            let store = SourceBlockStore::new_with_tail(
                source.clone(),
                &plans,
                SourceBlockOptions {
                    block_bytes: request.runtime.source_block_bytes,
                    merge_gap_bytes: request.runtime.source_block_merge_gap_bytes,
                    get_concurrency: request.runtime.source_get_concurrency,
                    window_bytes: source_window_bytes,
                },
                Arc::clone(&source_budget),
                preloaded_tail,
            )?;
            block_stores.push(Arc::clone(&store));
            // Start prefetching source blocks immediately before spawning any workers so
            // S3 GETs are already in flight on the first poll.
            store.start_scheduler();

            // Longest-Processing-Time-First (LPT) scheduling: when the entire archive fits
            // inside the resident source window, dispatch largest objects first so a big
            // asset never lands as a tail straggler after all small files finish.
            if source.len() <= source_window_bytes as u64 {
                plans.sort_by(|left, right| {
                    right
                        .size
                        .cmp(&left.size)
                        .then_with(|| left.source_offset.cmp(&right.source_offset))
                });
            }

            tracing::info!(
                archive_index,
                source_zip_bytes = source.len(),
                planned_entries = plans.len(),
                source_block_bytes = request.runtime.source_block_bytes,
                source_block_merge_gap_bytes = request.runtime.source_block_merge_gap_bytes,
                source_get_concurrency = request.runtime.source_get_concurrency,
                source_window_bytes,
                max_parallel_transfers = request.runtime.max_parallel_transfers,
                "planned source block schedule"
            );
            for plan in plans {
                let task_store = Arc::clone(&store);
                let state = state.clone();
                let destination_bucket = request.dest_bucket_name.clone();
                let marker_replacements = marker_replacements.clone();
                let destination_object = destination_objects.get(&plan.relative_key).cloned();
                let put_diagnostics = put_diagnostics.clone();
                let put_retry_coordinator = put_retry_coordinator.clone();
                let put_retry = request.runtime.put_object_retry.clone();
                let uses_multipart =
                    marker_replacements.is_none() && plan.size >= MULTIPART_THRESHOLD_BYTES;
                let multipart_slot = if uses_multipart {
                    Some((multipart_limits.queue_entry().await, Arc::clone(&abandoned)))
                } else {
                    None
                };
                let parts_per_entry = multipart_limits.parts_per_entry;
                let stats = Arc::clone(&stats);

                scheduler
                    .spawn(async move {
                        let task_started = std::time::Instant::now();
                        let outcome = async {
                            // Large marker-free entries use deterministic parallel multipart
                            // upload to saturate the NIC across multiple S3 connections.
                            if let Some((entry_slot, abandoned)) = multipart_slot {
                                let put_started = std::time::Instant::now();
                                let precondition =
                                    destination_write_precondition(destination_object.as_ref());
                                let result = upload_large_entry_multipart(
                                    PutContext {
                                        destination_s3: &state.destination_s3,
                                        destination_bucket: &destination_bucket,
                                        retry: &put_retry,
                                        retry_coordinator: &put_retry_coordinator,
                                        diagnostics: &put_diagnostics,
                                        stats: &stats,
                                        work_deadline: deadlines.work(),
                                    },
                                    MultipartShared {
                                        retry_coordinator: Arc::clone(&put_retry_coordinator),
                                        diagnostics: Arc::clone(&put_diagnostics),
                                        stats: Arc::clone(&stats),
                                        parts_per_entry,
                                        abandoned,
                                    },
                                    entry_slot,
                                    &task_store,
                                    &plan,
                                    destination_object.as_ref(),
                                    precondition,
                                )
                                .await;
                                stats.add_transfer_put_wait_micros(crate::util::duration_micros(
                                    put_started.elapsed(),
                                ));
                                return result;
                            }

                            let prepare_started = std::time::Instant::now();
                            let prepared = prepare_zip_entry_upload(
                                &task_store,
                                &plan,
                                marker_replacements,
                                destination_object.as_ref(),
                                &stats,
                                spool_limit_bytes,
                            )
                            .await;
                            stats.add_transfer_prepare_micros(crate::util::duration_micros(
                                prepare_started.elapsed(),
                            ));
                            let Some(payload) = prepared? else {
                                return Ok(());
                            };

                            let put_started = std::time::Instant::now();
                            let precondition =
                                destination_write_precondition(destination_object.as_ref());
                            let result = upload_payload(
                                PutContext {
                                    destination_s3: &state.destination_s3,
                                    destination_bucket: &destination_bucket,
                                    retry: &put_retry,
                                    retry_coordinator: &put_retry_coordinator,
                                    diagnostics: &put_diagnostics,
                                    stats: &stats,
                                    work_deadline: deadlines.work(),
                                },
                                &plan.destination_key,
                                payload,
                                precondition,
                            )
                            .await;
                            stats.add_transfer_put_wait_micros(crate::util::duration_micros(
                                put_started.elapsed(),
                            ));
                            result
                        }
                        .await;
                        stats.add_transfer_task_total_micros(crate::util::duration_micros(
                            task_started.elapsed(),
                        ));
                        outcome
                    })
                    .await?;
            }
        }

        scheduler.finish().await
    }
    .await;
    if let Err(error) = &transfer_result {
        for store in &block_stores {
            store.cancel(format!("transfer scheduling cancelled: {error}"));
        }
    }
    // A planning error in a later archive can leave earlier workers running.
    // Join them before taking the upload IDs queued by their drop guards.
    let task_drain_result = if transfer_result.is_err() {
        scheduler.abort_and_drain().await
    } else {
        Ok(())
    };
    let (bodies, ()) = tokio::join!(
        abort_and_drain_body_tasks(&block_stores, &task_drain_budget),
        abandoned.abort(
            &state.destination_s3,
            &request.dest_bucket_name,
            &task_drain_budget
        )
    );
    let body_drain_result = task_drain_result.and(bodies);
    for (archive_index, source) in archive_diagnostics_sources {
        log_source_diagnostics(archive_index, &source, &stats);
    }
    log_put_diagnostics(&request.runtime.put_object_retry, &put_diagnostics, &stats);
    match (transfer_result, body_drain_result) {
        (Ok(()), Ok(())) => Ok(()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
        (Err(error), Err(drain_error)) => {
            Err(error).context(format!("source task cleanup also failed: {drain_error}"))
        }
    }
}

/// Only failed or cancelled uploads take the lock. Aborts run in the invocation's
/// shared drain window, so they cannot delay failure publication or the callback.
#[derive(Default)]
struct AbandonedUploads(Mutex<Vec<(String, String)>>);

impl AbandonedUploads {
    async fn abort(&self, s3: &S3Client, bucket: &str, budget: &TaskDrainBudget) {
        let uploads = std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()));
        if uploads.is_empty() {
            return;
        }
        let aborts = stream::iter(uploads).for_each_concurrent(
            MULTIPART_PART_CONCURRENCY,
            |(key, id)| async move {
                if let Err(error) = s3.abort_multipart_upload(bucket, &key, &id).await
                    && error.service_code() != Some("NoSuchUpload")
                {
                    tracing::warn!(
                        kind = error.error_kind(),
                        "could not abort incomplete multipart upload"
                    );
                }
            },
        );
        if tokio::time::timeout_at(budget.deadline(), aborts)
            .await
            .is_err()
        {
            tracing::warn!("multipart cleanup exhausted the task drain budget");
        }
    }
}

enum MultipartCompletion {
    Completed,
    Reconciled,
}

/// Owned handles for the spawned part uploads, which outlive the borrows in `PutContext`.
struct MultipartShared {
    abandoned: Arc<AbandonedUploads>,
    retry_coordinator: Arc<RetryCoordinator>,
    diagnostics: Arc<WriteDiagnostics>,
    stats: Arc<DeploymentStats>,
    parts_per_entry: usize,
}

/// Deterministic parallel 8 MiB multipart upload for large marker-free ZIP entries
/// (`>= 32 MiB`).
///
/// For cataloged archives where the destination already has a same-sized multipart object,
/// performs one `HeadObject` probe on `x-amz-meta-shin-content-md5` to skip unchanged
/// large binaries without reading or transferring a single byte.
#[allow(clippy::too_many_arguments)]
async fn upload_large_entry_multipart(
    context: PutContext<'_>,
    shared: MultipartShared,
    entry_slot: MultipartEntrySlot,
    store: &Arc<SourceBlockStore>,
    plan: &ZipEntryPlan,
    destination_object: Option<&DestinationObject>,
    precondition: Option<DestinationWritePrecondition>,
) -> Result<()> {
    // Skip-unchanged probe for previously multipart-uploaded large objects.
    if let (Some(integrity), Some(dest)) = (&plan.trusted_integrity, destination_object)
        && dest.size == Some(plan.size)
        && dest.etag.as_deref().is_some_and(|etag| etag.contains('-'))
        && let Ok(head) = context
            .destination_s3
            .head_object(context.destination_bucket, &plan.destination_key, true)
            .await
        && head.sse_s3_compatible
        && head.content_length == Some(plan.size)
        && head
            .metadata
            .get(MULTIPART_CONTENT_MD5_METADATA_KEY)
            .is_some_and(|md5| md5 == &integrity.md5)
    {
        // Release the entry's planned block claims since we skipped reading it.
        let _claim = store.claim_zip_entry_attempt(plan);
        context.stats.add_catalog_skip();
        return Ok(());
    }

    let _entry_permit = entry_slot
        .await
        .context("multipart entry limit closed unexpectedly")?;

    let metadata_storage = plan
        .trusted_integrity
        .as_ref()
        .map(|integrity| (MULTIPART_CONTENT_MD5_METADATA_KEY, integrity.md5.as_str()));
    let metadata_slice: &[(&str, &str)] = match &metadata_storage {
        Some(pair) => std::slice::from_ref(pair),
        None => &[],
    };

    let upload_id = multipart_request(
        context.retry,
        context.retry_coordinator,
        context.diagnostics,
        context.work_deadline,
        || {
            context.destination_s3.create_multipart_upload(
                context.destination_bucket,
                &plan.destination_key,
                resolved_content_type(&plan.destination_key),
                metadata_slice,
            )
        },
    )
    .await
    .with_context(|| {
        format!(
            "failed to create multipart upload for {}",
            sanitize_diagnostic(&plan.destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
        )
    })?;

    let upload_id = DropGuard::new(upload_id, |id| {
        shared
            .abandoned
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push((plan.destination_key.clone(), id));
    });
    let outcome = drive_multipart_parts_and_complete(
        &context,
        &shared,
        store,
        plan,
        &upload_id,
        precondition.as_ref(),
    )
    .await?;
    // A matching object may have been committed by a concurrent writer. In
    // that case our own ID may still be open and must also be cleaned up.
    if matches!(outcome, MultipartCompletion::Completed) {
        drop(DropGuard::dismiss(upload_id));
    }
    context.stats.add_uploaded_object(plan.size);
    Ok(())
}

async fn drive_multipart_parts_and_complete(
    context: &PutContext<'_>,
    shared: &MultipartShared,
    store: &Arc<SourceBlockStore>,
    plan: &ZipEntryPlan,
    upload_id: &str,
    precondition: Option<&DestinationWritePrecondition>,
) -> Result<MultipartCompletion> {
    let mut reader = zip_entry_reader(
        Arc::clone(store),
        plan.clone(),
        Some(TransferFetchStats {
            stats: Arc::clone(&shared.stats),
            phase: SourceFetchPhase::Put,
        }),
    )?;

    let mut full_crc32 = Crc32Hasher::new();
    // Only an authenticated catalog gives the whole-entry MD5 something to be compared
    // with. S3 checks every part and the completed object against CRC32 either way.
    let mut full_md5 = plan.trusted_integrity.is_some().then(Md5::new);
    let mut total_bytes = 0_u64;
    let mut part_number = 0_u32;
    let mut completed_parts: Vec<CompletedPart> = Vec::new();
    // Parts run as their own tasks: a future that is only polled from this loop makes no
    // progress while the loop waits for source bytes or decompresses the next part.
    // Dropping the set on an early return aborts whatever is still in flight.
    let mut in_flight: JoinSet<Result<CompletedPart>> = JoinSet::new();

    loop {
        while in_flight.len() >= shared.parts_per_entry {
            join_part(&mut in_flight, &mut completed_parts).await?;
        }
        while let Some(finished) = in_flight.try_join_next() {
            completed_parts.push(flatten_part(finished)?);
        }

        let remaining = plan.size.saturating_sub(total_bytes);
        let capacity = usize::try_from(remaining)
            .unwrap_or(usize::MAX)
            .clamp(1, MULTIPART_PART_BYTES);
        let mut part_buf = Vec::with_capacity(capacity);
        let mut part_crc32 = Crc32Hasher::new();
        while part_buf.len() < MULTIPART_PART_BYTES {
            let filled = part_buf.len();
            let read = reader
                .read_buf(
                    &mut (&mut part_buf)
                        .limit(ZIP_ENTRY_READ_CHUNK_BYTES.min(MULTIPART_PART_BYTES - filled)),
                )
                .await?;
            if read == 0 {
                break;
            }
            total_bytes = total_bytes.saturating_add(read as u64);
            validate_zip_entry_size_not_exceeded(plan, total_bytes)?;
            let slice = &part_buf[filled..];
            part_crc32.update(slice);
            if let Some(md5) = full_md5.as_mut() {
                md5.update(slice);
            }
        }

        if part_buf.is_empty() {
            break;
        }

        part_number = part_number.saturating_add(1);
        full_crc32.combine(&part_crc32);
        in_flight.spawn(upload_part_with_retry(
            PartUpload {
                destination_s3: context.destination_s3.clone(),
                bucket: context.destination_bucket.to_string(),
                key: plan.destination_key.clone(),
                upload_id: upload_id.to_string(),
                part_number,
                bytes: Bytes::from(part_buf),
                crc32_base64: crc32_to_base64(part_crc32.finalize()),
            },
            context.retry.clone(),
            Arc::clone(&shared.retry_coordinator),
            Arc::clone(&shared.diagnostics),
            context.work_deadline,
        ));
    }

    // Validate the complete entry's size, CRC32, and authenticated MD5 BEFORE completing
    // the multipart upload so corrupted archives can never become visible in S3.
    drop(reader);
    let full_crc32 = full_crc32.finalize();
    validate_zip_entry_output(plan, total_bytes, full_crc32)?;
    if let Some(md5) = full_md5 {
        plan.validate_trusted_md5(&finalize_digest(md5))?;
    }

    while !in_flight.is_empty() {
        join_part(&mut in_flight, &mut completed_parts).await?;
    }

    completed_parts.sort_by_key(|part| part.number);
    // S3 has checked the part bytes against their CRC32, so under SSE-S3 each returned part
    // ETag is the part's MD5 and the object ETag is the MD5 of those digests.
    let mut compound = Md5::new();
    for part in &completed_parts {
        compound.update(part_etag_md5(&part.etag).ok_or_else(|| {
            anyhow!(
                "destination UploadPart {} for {} returned ETag {}, which is not an MD5; destination objects must use SSE-S3",
                part.number,
                sanitize_diagnostic(&plan.destination_key, MAX_DIAGNOSTIC_VALUE_BYTES),
                sanitize_diagnostic(&part.etag, MAX_DIAGNOSTIC_VALUE_BYTES),
            )
        })?);
    }
    let expected_multipart_etag =
        format!("{}-{}", finalize_digest(compound), completed_parts.len());
    let completed_parts = completed_parts
        .into_iter()
        .map(|part| (part.number, part.etag))
        .collect::<Vec<_>>();

    let (if_match, if_none_match) = match precondition {
        Some(DestinationWritePrecondition::IfMatch(etag)) => (Some(etag.as_str()), None),
        Some(DestinationWritePrecondition::IfNoneMatch) => (None, Some("*")),
        None => (None, None),
    };
    let checksum = crc32_to_base64(full_crc32);
    let result = multipart_request(
        context.retry,
        context.retry_coordinator,
        context.diagnostics,
        context.work_deadline,
        || {
            context.destination_s3.complete_multipart_upload(
                context.destination_bucket,
                &plan.destination_key,
                upload_id,
                &completed_parts,
                &checksum,
                if_match,
                if_none_match,
            )
        },
    )
    .await;
    let output = match result {
        Ok(output) => output,
        Err(error) => {
            let conflict = is_conditional_write_conflict(&error);
            if conflict {
                context.stats.add_conditional_conflict();
            }
            // Never replay a 409 against the same upload ID. S3 requires new
            // parts, which would also require a new destination precondition.
            if (conflict
                || error.service_code() == Some("NoSuchUpload")
                || is_retryable_write_error(&error)
                || matches!(error, AwsError::ResponseError { status: 200, .. }))
                && Instant::now() < context.work_deadline
                && destination_matches(
                    context,
                    &plan.destination_key,
                    total_bytes,
                    &expected_multipart_etag,
                )
                .await
            {
                return Ok(MultipartCompletion::Reconciled);
            }
            return Err(error).with_context(|| {
                format!(
                    "failed to complete multipart upload for {}",
                    sanitize_diagnostic(&plan.destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
                )
            });
        }
    };

    if let Some(encryption) = output.server_side_encryption.as_deref()
        && encryption != "AES256"
    {
        return Err(anyhow!(
            "destination CompleteMultipartUpload for {} used server-side encryption {}; destination objects must use SSE-S3",
            sanitize_diagnostic(&plan.destination_key, MAX_DIAGNOSTIC_VALUE_BYTES),
            sanitize_diagnostic(encryption, MAX_DIAGNOSTIC_VALUE_BYTES),
        ));
    }
    let actual_etag = output.etag.as_deref().and_then(normalize_etag);
    if actual_etag.as_deref() != Some(&expected_multipart_etag) {
        return Err(anyhow!(
            "destination CompleteMultipartUpload for {} returned ETag {} but uploaded parts have deterministic ETag {expected_multipart_etag}; destination objects must use SSE-S3",
            sanitize_diagnostic(&plan.destination_key, MAX_DIAGNOSTIC_VALUE_BYTES),
            sanitize_diagnostic(
                actual_etag.as_deref().unwrap_or("<missing>"),
                MAX_DIAGNOSTIC_VALUE_BYTES
            ),
        ));
    }

    Ok(MultipartCompletion::Completed)
}

struct PartUpload {
    destination_s3: S3Client,
    bucket: String,
    key: String,
    upload_id: String,
    part_number: u32,
    bytes: Bytes,
    crc32_base64: String,
}

#[derive(Debug)]
struct CompletedPart {
    number: u32,
    etag: String,
}

fn part_etag_md5(etag: &str) -> Option<[u8; 16]> {
    let digest = normalize_etag(etag)?;
    let (pairs, []) = digest.as_bytes().as_chunks::<2>() else {
        return None;
    };
    let pairs: &[[u8; 2]; 16] = pairs.try_into().ok()?;
    let mut md5 = [0_u8; 16];
    for (byte, hex) in md5.iter_mut().zip(pairs) {
        *byte = u8::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok()?;
    }
    Some(md5)
}

fn flatten_part(
    joined: std::result::Result<Result<CompletedPart>, tokio::task::JoinError>,
) -> Result<CompletedPart> {
    joined.context("multipart part upload task failed")?
}

async fn join_part(
    in_flight: &mut JoinSet<Result<CompletedPart>>,
    completed: &mut Vec<CompletedPart>,
) -> Result<()> {
    if let Some(finished) = in_flight.join_next().await {
        completed.push(flatten_part(finished)?);
    }
    Ok(())
}

async fn upload_part_with_retry(
    part: PartUpload,
    retry: PutObjectRetryOptions,
    retry_coordinator: Arc<RetryCoordinator>,
    diagnostics: Arc<WriteDiagnostics>,
    work_deadline: Instant,
) -> Result<CompletedPart> {
    let number = part.part_number;
    let etag = multipart_request(
        &retry,
        &retry_coordinator,
        &diagnostics,
        work_deadline,
        || {
            part.destination_s3.upload_part(
                &part.bucket,
                &part.key,
                &part.upload_id,
                number,
                &part.crc32_base64,
                part.bytes.clone(),
            )
        },
    )
    .await
    .with_context(|| {
        format!(
            "failed to upload part {number} of {}",
            sanitize_diagnostic(&part.key, MAX_DIAGNOSTIC_VALUE_BYTES)
        )
    })?;
    Ok(CompletedPart { number, etag })
}

/// Each multipart operation owns its attempt budget. Parts retain their bytes,
/// and completion always uses the same part list, checksum and preconditions.
async fn multipart_request<T, F: Future<Output = Result<T, AwsError>>>(
    retry: &PutObjectRetryOptions,
    coordinator: &RetryCoordinator,
    diagnostics: &WriteDiagnostics,
    deadline: Instant,
    mut send: impl FnMut() -> F,
) -> Result<T, AwsError> {
    let mut attempt = 1;
    loop {
        if !coordinator
            .wait_for_throttle_cooldown_before_deadline(diagnostics, deadline)
            .await
            || Instant::now() >= deadline
        {
            return Err(AwsError::TimeoutError(
                "multipart request reached deployment work deadline".into(),
            ));
        }
        diagnostics.wire_attempts.fetch_add(1, Ordering::Relaxed);
        let error = match send().await {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        let throttled = error
            .service_code()
            .is_some_and(crate::util::is_throttle_error_code);
        diagnostics.record_failure(&error, throttled);
        if attempt >= retry.max_attempts
            || !is_retryable_write_error(&error)
            || is_conditional_write_conflict(&error)
            || !wait_for_write_retry_before_deadline(
                coordinator,
                diagnostics,
                retry,
                attempt,
                throttled,
                deadline,
            )
            .await
        {
            return Err(error);
        }
        attempt += 1;
        diagnostics.retry_attempts.fetch_add(1, Ordering::Relaxed);
    }
}

pub(super) fn catalog_skips_zip_entry(
    plan: &ZipEntryPlan,
    has_source_markers: bool,
    destination_object: Option<&DestinationObject>,
    stats: &DeploymentStats,
) -> bool {
    let skip = !has_source_markers
        && plan
            .trusted_integrity
            .as_ref()
            .zip(destination_object)
            .is_some_and(|(integrity, object)| {
                destination_md5_and_size_match(object, &integrity.md5, integrity.size)
            });
    if skip {
        stats.add_catalog_skip();
    }
    skip
}

pub(super) async fn prepare_zip_entry_upload(
    store: &Arc<SourceBlockStore>,
    plan: &ZipEntryPlan,
    marker_replacements: Option<Arc<MarkerReplacements>>,
    destination_object: Option<&DestinationObject>,
    stats: &Arc<DeploymentStats>,
    spool_limit_bytes: u64,
) -> Result<Option<UploadPayload>> {
    if marker_replacements.is_none() && !should_compare_marker_free_entry(plan, destination_object)
    {
        // Fast path for small marker-free entries (<= 256 KiB): decode synchronously from
        // the resident source block without spawning a producer task, channel, or async
        // decompression wrapper, release block claims immediately, and upload with an
        // upfront `Content-MD5` header.
        if plan.size <= SMALL_ENTRY_SYNC_DECODE_MAX_BYTES {
            let fetch_stats = TransferFetchStats {
                stats: Arc::clone(stats),
                phase: SourceFetchPhase::Prepare,
            };
            let (bytes, etag_md5) =
                decode_small_zip_entry_sync(store, plan, Some(&fetch_stats)).await?;
            let payload = UploadPayload::from_spooled_bytes(
                bytes,
                stats.detailed_failure_diagnostics_enabled(),
            );
            payload.body_state().record_etag_md5(etag_md5);
            return Ok(Some(payload));
        }

        return Ok(Some(UploadPayload::from_zip_entry(
            store.clone(),
            plan.clone(),
            plan.size,
            stats,
            stats.detailed_failure_diagnostics_enabled(),
        )));
    }

    if marker_replacements.is_none() && plan.trusted_integrity.is_none() {
        stats.add_catalog_fallback_hash_attempt();
    } else {
        stats.add_md5_hash_attempt();
    }
    let prepared = prepare_zip_entry_for_comparison(
        store.clone(),
        plan,
        marker_replacements,
        stats,
        spool_limit_bytes,
    )
    .await?;

    if prepared
        .etag
        .as_deref()
        .is_some_and(|etag| destination_object_etag_matches(destination_object, etag))
    {
        stats.add_md5_skip();
        stats.add_skipped_object();
        return Ok(None);
    }

    if prepared.marker_spooled {
        stats.add_marker_spooled_upload();
    }

    if !prepared.spooled {
        store.retain_zip_entry_for_replay(plan);
    }

    if let Some(etag) = prepared.etag {
        prepared.payload.body_state().record_etag_md5(etag);
    }
    Ok(Some(prepared.payload))
}

/// Total bytes the comparison pass may hold across all in-flight entries. Each scheduled
/// entry spools at most `spool_limit_bytes`, and the scheduler admits at most
/// `max_parallel_transfers` of them, so dividing the two bounds the whole deployment
/// without any runtime accounting.
pub(super) const COMPARISON_SPOOL_TOTAL_BUDGET_BYTES: u64 = 16 * 1024 * 1024;

pub(super) fn comparison_spool_limit_bytes(max_parallel_transfers: usize) -> u64 {
    COMPARISON_SPOOL_TOTAL_BUDGET_BYTES / (max_parallel_transfers.max(1) as u64)
}

pub(super) fn should_compare_marker_free_entry(
    plan: &ZipEntryPlan,
    destination_object: Option<&DestinationObject>,
) -> bool {
    plan.trusted_integrity.is_none()
        && destination_object.is_some_and(|object| object.size == Some(plan.size))
}

async fn prepare_zip_entry_for_comparison(
    store: Arc<SourceBlockStore>,
    plan: &ZipEntryPlan,
    marker_replacements: Option<Arc<MarkerReplacements>>,
    stats: &Arc<DeploymentStats>,
    spool_limit_bytes: u64,
) -> Result<PreparedUploadPayload> {
    if let Some(replacements) = marker_replacements {
        stats.add_marker_planning_pass();
        let (planned, spooled) = plan_marker_zip_entry_spooled(
            store.clone(),
            plan.clone(),
            &replacements,
            spool_limit_bytes,
            Some(TransferFetchStats {
                stats: Arc::clone(stats),
                phase: SourceFetchPhase::Prepare,
            }),
        )
        .await?;
        let etag = Some(planned.md5);
        validate_put_object_size(plan, planned.output_bytes)?;
        let (payload, spooled, marker_spooled) = match spooled {
            Some(bytes) => (
                UploadPayload::from_spooled_bytes(
                    bytes,
                    stats.detailed_failure_diagnostics_enabled(),
                ),
                true,
                true,
            ),
            None => (
                UploadPayload::from_marker_zip_entry(
                    store,
                    plan.clone(),
                    planned.output_bytes,
                    replacements,
                    Arc::clone(stats),
                    stats.detailed_failure_diagnostics_enabled(),
                ),
                false,
                false,
            ),
        };
        Ok(PreparedUploadPayload {
            payload,
            etag,
            spooled,
            marker_spooled,
        })
    } else {
        let hashed =
            hash_zip_entry_reader(store.clone(), plan.clone(), spool_limit_bytes, stats).await?;
        let spooled = hashed.spooled.is_some();
        let payload = match hashed.spooled {
            Some(bytes) => UploadPayload::from_spooled_bytes(
                bytes,
                stats.detailed_failure_diagnostics_enabled(),
            ),
            None => UploadPayload::from_zip_entry(
                store,
                plan.clone(),
                plan.size,
                stats,
                stats.detailed_failure_diagnostics_enabled(),
            ),
        };
        Ok(PreparedUploadPayload {
            payload,
            etag: Some(hashed.etag),
            spooled,
            marker_spooled: false,
        })
    }
}

pub(super) fn compile_marker_replacements(
    markers: &HashMap<String, String>,
) -> Result<Option<Arc<MarkerReplacements>>> {
    if markers.is_empty() {
        Ok(None)
    } else {
        MarkerReplacements::new(markers).map(Arc::new).map(Some)
    }
}

pub(super) async fn upload_payload(
    context: PutContext<'_>,
    destination_key: &str,
    payload: UploadPayload,
    precondition: Option<DestinationWritePrecondition>,
) -> Result<()> {
    let mut last_error = None;
    let content_type = resolved_content_type(destination_key);
    let content_length = payload.content_length();
    let content_md5 = payload.body_state().etag_md5().and_then(md5_hex_to_base64);
    let content_crc32 = if content_md5.is_none() {
        payload.marker_free_crc32().map(crc32_to_base64)
    } else {
        None
    };

    let max_attempts = context.retry.max_attempts.max(1);
    for attempt in 1..=max_attempts {
        if !context
            .retry_coordinator
            .wait_for_throttle_cooldown_before_deadline(context.diagnostics, context.work_deadline)
            .await
        {
            return Err(anyhow!(
                "destination PutObject throttle cooldown for {} reaches or exceeds the deployment work deadline",
                sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
            ));
        }
        payload.reset_attempt_diagnostics();
        let body = payload_body(&payload);
        context
            .diagnostics
            .wire_attempts
            .fetch_add(1, Ordering::Relaxed);
        let attempt_started = context
            .diagnostics
            .detailed_failure_diagnostics_enabled()
            .then(Instant::now);

        let (if_match, if_none_match) = match precondition.as_ref() {
            Some(DestinationWritePrecondition::IfMatch(etag)) => (Some(etag.as_str()), None),
            Some(DestinationWritePrecondition::IfNoneMatch) => (None, Some("*")),
            None => (None, None),
        };
        let result = context
            .destination_s3
            .put_object(PutObjectInput {
                bucket: context.destination_bucket,
                key: destination_key,
                content_type,
                content_length,
                content_md5_base64: content_md5.as_deref(),
                content_crc32_base64: content_crc32.as_deref(),
                if_match,
                if_none_match,
                body,
            })
            .await;
        let attempt_elapsed = attempt_started.map_or(Duration::ZERO, |started| started.elapsed());

        match result {
            Ok(output) => {
                verify_put_etag(destination_key, &payload, &output)?;
                context.stats.add_uploaded_object(content_length);
                return Ok(());
            }
            Err(error) => {
                let code = write_error_code(&error);
                let throttled = code
                    .as_deref()
                    .is_some_and(crate::util::is_throttle_error_code);
                context.diagnostics.record_put_failure(
                    &error,
                    throttled,
                    attempt_elapsed,
                    &payload,
                );
                let conditional_conflict = is_conditional_write_conflict(&error);
                if conditional_conflict {
                    context.stats.add_conditional_conflict();
                }
                if let Some(validation_error) = payload.body_state().validation_error() {
                    return Err(anyhow!(validation_error.to_string())).with_context(|| {
                        format!(
                            "source validation failed while uploading {}",
                            sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
                        )
                    });
                }
                let retryable = if conditional_conflict {
                    is_retryable_conditional_write_conflict(&error)
                } else {
                    is_retryable_write_error(&error)
                };
                let ambiguous_transport = matches!(
                    error,
                    crate::aws::AwsError::DispatchFailure { .. }
                        | crate::aws::AwsError::TimeoutError(_)
                );
                if (conditional_conflict || (ambiguous_transport && attempt == max_attempts))
                    && reconcile_conditional_put(&context, destination_key, &payload).await
                {
                    context.stats.add_uploaded_object(content_length);
                    return Ok(());
                }
                if retryable && attempt < max_attempts {
                    if !wait_for_write_retry_before_deadline(
                        context.retry_coordinator,
                        context.diagnostics,
                        context.retry,
                        attempt,
                        throttled,
                        context.work_deadline,
                    )
                    .await
                    {
                        return Err(error).with_context(|| {
                            format!(
                                "not retrying destination PutObject for {} because its retry wait reaches or exceeds the deployment work deadline",
                                sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
                            )
                        });
                    }
                    context
                        .diagnostics
                        .retry_attempts
                        .fetch_add(1, Ordering::Relaxed);
                    let diagnostic = sanitize_diagnostic(
                        &write_error_message(&error),
                        MAX_DIAGNOSTIC_VALUE_BYTES,
                    );
                    tracing::warn!(
                        destination_key,
                        attempt,
                        max_attempts,
                        error_code = ?code.as_deref(),
                        error = %diagnostic,
                        "destination PutObject attempt failed; retrying"
                    );
                    last_error = Some(error);
                    continue;
                }
                if code.as_deref() == Some("BadDigest") && content_md5.is_some() {
                    return Err(error).with_context(|| {
                        format!(
                            "source bytes for {} do not match their expected MD5",
                            sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
                        )
                    });
                }
                return Err(error).with_context(|| {
                    format!(
                        "failed to upload {}",
                        sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
                    )
                });
            }
        }
    }

    Err(last_error.map(|error| anyhow!(error)).unwrap_or_else(|| {
        anyhow!(
            "failed to upload {}",
            sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES)
        )
    }))
}

fn verify_put_etag(
    destination_key: &str,
    payload: &UploadPayload,
    output: &PutObjectOutput,
) -> Result<()> {
    let (Some(expected), Some(actual)) = (
        payload.body_state().etag_md5(),
        output.etag.as_deref().and_then(normalize_etag),
    ) else {
        return Ok(());
    };
    if actual == expected {
        return Ok(());
    }
    let encryption = output
        .server_side_encryption
        .as_deref()
        .unwrap_or("not reported");
    Err(anyhow!(
        "destination PutObject for {} returned ETag {} but the uploaded bytes have MD5 {expected}; \
         destination objects must use SSE-S3 (server-side encryption: {})",
        sanitize_diagnostic(destination_key, MAX_DIAGNOSTIC_VALUE_BYTES),
        sanitize_diagnostic(&actual, MAX_DIAGNOSTIC_VALUE_BYTES),
        sanitize_diagnostic(encryption, MAX_DIAGNOSTIC_VALUE_BYTES),
    ))
}

pub(super) fn payload_body(payload: &UploadPayload) -> HttpBody {
    match payload {
        UploadPayload::Bytes { bytes, .. } => HttpBody::from_bytes(bytes.clone()),
        UploadPayload::ZipEntry {
            store,
            plan,
            content_length,
            body_state,
            body_attempts,
            marker_replacements,
            deployment_stats,
        } => match (marker_replacements, deployment_stats) {
            (Some(marker_replacements), Some(deployment_stats)) => marker_zip_entry_body(
                store.clone(),
                plan.clone(),
                *content_length,
                Arc::clone(body_state),
                Arc::clone(body_attempts),
                MarkerBodyContext {
                    replacements: Arc::clone(marker_replacements),
                    stats: Arc::clone(deployment_stats),
                },
                Some(TransferFetchStats {
                    stats: Arc::clone(deployment_stats),
                    phase: SourceFetchPhase::Put,
                }),
            ),
            _ => zip_entry_body(
                store.clone(),
                plan.clone(),
                *content_length,
                Arc::clone(body_state),
                Arc::clone(body_attempts),
                deployment_stats.as_ref().map(|stats| TransferFetchStats {
                    stats: Arc::clone(stats),
                    phase: SourceFetchPhase::Put,
                }),
            ),
        },
    }
}

async fn reconcile_conditional_put(
    context: &PutContext<'_>,
    destination_key: &str,
    payload: &UploadPayload,
) -> bool {
    let Some(expected_identity) = payload.body_state().etag_md5() else {
        return false;
    };
    destination_matches(
        context,
        destination_key,
        payload.content_length(),
        expected_identity,
    )
    .await
}

async fn destination_matches(
    context: &PutContext<'_>,
    destination_key: &str,
    expected_size: u64,
    expected_identity: &str,
) -> bool {
    let head = match context
        .destination_s3
        .head_object(context.destination_bucket, destination_key, false)
        .await
    {
        Ok(head) => head,
        Err(error) => {
            let diagnostic = sanitize_diagnostic(&error.to_string(), MAX_DIAGNOSTIC_VALUE_BYTES);
            tracing::warn!(
                destination_key,
                error = %diagnostic,
                "could not reconcile an ambiguous destination write"
            );
            return false;
        }
    };

    let size_matches = head.content_length == Some(expected_size);
    let content_identity_matches =
        head.etag.as_deref().and_then(normalize_etag).as_deref() == Some(expected_identity);
    if !head.sse_s3_compatible || !size_matches || !content_identity_matches {
        return false;
    }
    tracing::info!(
        destination_key,
        "ambiguous write matched the intended object"
    );
    true
}

fn destination_object_etag_matches(
    destination_object: Option<&DestinationObject>,
    expected_etag: &str,
) -> bool {
    destination_object.and_then(|object| object.etag.as_deref()) == Some(expected_etag)
}

fn validate_put_object_size(plan: &ZipEntryPlan, output_len: u64) -> Result<()> {
    if output_len > S3_SINGLE_PUT_LIMIT {
        return Err(anyhow!(
            "marker-expanded entry `{}` is {output_len} bytes, larger than the S3 single PutObject limit",
            sanitize_diagnostic(&plan.relative_key, MAX_DIAGNOSTIC_VALUE_BYTES)
        ));
    }
    Ok(())
}

async fn hash_zip_entry_reader(
    store: Arc<SourceBlockStore>,
    plan: ZipEntryPlan,
    spool_limit_bytes: u64,
    stats: &Arc<DeploymentStats>,
) -> Result<HashedZipEntry> {
    let reader = zip_entry_reader(
        store,
        plan.clone(),
        Some(TransferFetchStats {
            stats: Arc::clone(stats),
            phase: SourceFetchPhase::Prepare,
        }),
    )?;
    let (etag, _, _, spooled) = digest_async_reader(reader, &plan, spool_limit_bytes).await?;
    Ok(HashedZipEntry {
        etag,
        spooled: spooled.map(Bytes::from),
    })
}

struct HashedZipEntry {
    etag: String,
    spooled: Option<Bytes>,
}

pub(super) async fn digest_async_reader(
    mut reader: Pin<Box<dyn AsyncRead + Send>>,
    plan: &ZipEntryPlan,
    spool_limit_bytes: u64,
) -> Result<(String, u64, u32, Option<Vec<u8>>)> {
    let mut hasher = Md5::new();
    let mut crc32 = Crc32Hasher::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0; ZIP_ENTRY_READ_CHUNK_BYTES];
    let mut spool = (plan.size <= spool_limit_bytes)
        .then(|| Vec::with_capacity(usize::try_from(plan.size).unwrap_or(0)));

    loop {
        let bytes_read = reader.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }
        let next_bytes = bytes.saturating_add(bytes_read as u64);
        validate_zip_entry_size_not_exceeded(plan, next_bytes)?;
        hasher.update(&buffer[..bytes_read]);
        crc32.update(&buffer[..bytes_read]);
        if let Some(spool) = spool.as_mut() {
            spool.extend_from_slice(&buffer[..bytes_read]);
        }
        bytes = next_bytes;
    }

    let crc32 = crc32.finalize();
    validate_zip_entry_output(plan, bytes, crc32)?;
    let md5 = finalize_digest(hasher);
    plan.validate_trusted_md5(&md5)?;
    Ok((md5, bytes, crc32, spool))
}

#[cfg(test)]
pub(super) async fn read_async_reader_to_vec(
    mut reader: Pin<Box<dyn AsyncRead + Send>>,
    plan: &ZipEntryPlan,
) -> Result<(Vec<u8>, u64, u32)> {
    let mut bytes = Vec::new();
    let mut md5 = plan.trusted_integrity.is_some().then(Md5::new);
    let mut crc32 = Crc32Hasher::new();
    let mut total_bytes = 0_u64;
    let mut buffer = vec![0; ZIP_ENTRY_READ_CHUNK_BYTES];

    loop {
        let bytes_read = reader.read(&mut buffer).await?;
        if bytes_read == 0 {
            break;
        }
        let next_bytes = total_bytes.saturating_add(bytes_read as u64);
        validate_zip_entry_size_not_exceeded(plan, next_bytes)?;
        if let Some(md5) = md5.as_mut() {
            md5.update(&buffer[..bytes_read]);
        }
        crc32.update(&buffer[..bytes_read]);
        bytes.extend_from_slice(&buffer[..bytes_read]);
        total_bytes = next_bytes;
    }

    let crc32 = crc32.finalize();
    validate_zip_entry_output(plan, total_bytes, crc32)?;
    if let Some(md5) = md5 {
        plan.validate_trusted_md5(&finalize_digest(md5))?;
    }
    Ok((bytes, total_bytes, crc32))
}

#[cfg(test)]
pub(super) fn md5_hex(bytes: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(bytes);
    finalize_digest(hasher)
}

async fn abort_and_drain_body_tasks(
    stores: &[Arc<SourceBlockStore>],
    drain_budget: &TaskDrainBudget,
) -> Result<()> {
    let mut first_error = None;
    for store in stores {
        if let Err(error) = store
            .abort_and_drain_body_tasks(drain_budget.deadline())
            .await
            && first_error.is_none()
        {
            first_error = Some(error);
        }
    }
    first_error.map_or(Ok(()), Err)
}
