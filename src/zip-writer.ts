import * as fs from "node:fs";
import * as zlib from "node:zlib";

const LOCAL_FILE_HEADER_SIGNATURE = 0x04034b50;
const CENTRAL_DIRECTORY_HEADER_SIGNATURE = 0x02014b50;
const ZIP64_EOCD_SIGNATURE = 0x06064b50;
const ZIP64_EOCD_LOCATOR_SIGNATURE = 0x07064b50;
const EOCD_SIGNATURE = 0x06054b50;
const ZIP64_EXTRA_TAG = 0x0001;

const VERSION_NEEDED_DEFLATE = 20;
const VERSION_NEEDED_ZIP64 = 45;
const VERSION_MADE_BY_UNIX_PREFIX = 3 << 8;
const UTF8_GENERAL_PURPOSE_FLAG = 0x0800;
const METHOD_STORED = 0;
const METHOD_DEFLATED = 8;
// Fixed DOS timestamp: 1980-01-01 00:00:00 UTC for deterministic archives.
const FIXED_DOS_TIME = 0x0000;
const FIXED_DOS_DATE = 0x0021;
// Regular file (S_IFREG | 0o644) in the upper 16 bits of Unix external file attributes.
const UNIX_REGULAR_FILE_ATTRS = (0o100644 << 16) >>> 0;

const U16_MAX = 0xffff;
const U32_MAX = 0xffffffff;
const U32_MAX_BIGINT = 0xffffffffn;

const INCOMPRESSIBLE_EXTENSIONS = new Set([
  ".7z",
  ".aac",
  ".apk",
  ".avif",
  ".br",
  ".bz2",
  ".dmg",
  ".flac",
  ".gif",
  ".gz",
  ".ico",
  ".jar",
  ".jpeg",
  ".jpg",
  ".m4a",
  ".m4v",
  ".mov",
  ".mp3",
  ".mp4",
  ".ogg",
  ".opus",
  ".pdf",
  ".png",
  ".tgz",
  ".webm",
  ".webp",
  ".woff",
  ".woff2",
  ".xz",
  ".zip",
  ".zst",
]);

/** Compressible files up to this byte size are deflated in memory if compression saves bytes. */
export const ZIP_DEFLATE_MAX_BYTES = 16 * 1024 * 1024;
/** Files at or below this size are stored uncompressed to avoid inflate overhead. */
const ZIP_DEFLATE_MIN_BYTES = 64;

let fallbackCrcTable: Uint32Array | undefined;

function getFallbackCrcTable(): Uint32Array {
  if (fallbackCrcTable !== undefined) {
    return fallbackCrcTable;
  }
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) {
      c = (c & 1) !== 0 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    }
    table[i] = c >>> 0;
  }
  fallbackCrcTable = table;
  return table;
}

/**
 * Incremental IEEE 802.3 CRC-32 matching the ZIP specification.
 * Uses native SIMD `zlib.crc32` (Node >= 22.2) with a pure-JS fallback for Node 22.0-22.1.
 */
export function updateCrc32(chunk: Buffer, previous = 0): number {
  if (typeof zlib.crc32 === "function") {
    return zlib.crc32(chunk, previous);
  }
  const table = getFallbackCrcTable();
  let crc = (previous ^ 0xffffffff) >>> 0;
  for (let i = 0; i < chunk.length; i++) {
    crc = ((table[(crc ^ (chunk[i] ?? 0)) & 0xff] ?? 0) ^ (crc >>> 8)) >>> 0;
  }
  return (crc ^ 0xffffffff) >>> 0;
}

export function shouldAttemptDeflate(entryPath: string, sizeBytes: bigint): boolean {
  if (sizeBytes <= BigInt(ZIP_DEFLATE_MIN_BYTES) || sizeBytes > BigInt(ZIP_DEFLATE_MAX_BYTES)) {
    return false;
  }
  const lastSlash = entryPath.lastIndexOf("/");
  const baseName = lastSlash >= 0 ? entryPath.slice(lastSlash + 1) : entryPath;
  const lastDot = baseName.lastIndexOf(".");
  if (lastDot <= 0) {
    return true;
  }
  const ext = baseName.slice(lastDot).toLowerCase();
  return !INCOMPRESSIBLE_EXTENSIONS.has(ext);
}

interface CentralDirectoryRecord {
  readonly nameBytes: Buffer;
  readonly method: number;
  readonly crc32: number;
  readonly compressedSize: bigint;
  readonly uncompressedSize: bigint;
  readonly localHeaderOffset: bigint;
}

function writeAllSync(fd: number, data: Buffer): void {
  let written = 0;
  while (written < data.length) {
    written += fs.writeSync(fd, data, written, data.length - written);
  }
}

function writeAllAtSync(fd: number, data: Buffer, position: bigint): void {
  let written = 0;
  while (written < data.length) {
    const pos = position + BigInt(written);
    if (pos > BigInt(Number.MAX_SAFE_INTEGER)) {
      throw new Error(`ZIP archive offset exceeds safe integer range: ${pos}`);
    }
    const n = fs.writeSync(fd, data, written, data.length - written, Number(pos));
    written += n;
  }
}

function buildLocalFileHeader(
  nameBytes: Buffer,
  method: number,
  crc32: number,
  compressedSize: bigint,
  uncompressedSize: bigint,
  useZip64: boolean,
): Buffer {
  const extraLen = useZip64 ? 20 : 0;
  const header = Buffer.allocUnsafe(30 + nameBytes.length + extraLen);
  header.writeUInt32LE(LOCAL_FILE_HEADER_SIGNATURE, 0);
  header.writeUInt16LE(useZip64 ? VERSION_NEEDED_ZIP64 : VERSION_NEEDED_DEFLATE, 4);
  header.writeUInt16LE(UTF8_GENERAL_PURPOSE_FLAG, 6);
  header.writeUInt16LE(method, 8);
  header.writeUInt16LE(FIXED_DOS_TIME, 10);
  header.writeUInt16LE(FIXED_DOS_DATE, 12);
  header.writeUInt32LE(crc32 >>> 0, 14);
  header.writeUInt32LE(useZip64 ? U32_MAX : Number(compressedSize), 18);
  header.writeUInt32LE(useZip64 ? U32_MAX : Number(uncompressedSize), 22);
  header.writeUInt16LE(nameBytes.length, 26);
  header.writeUInt16LE(extraLen, 28);
  nameBytes.copy(header, 30);
  if (useZip64) {
    const extraOffset = 30 + nameBytes.length;
    header.writeUInt16LE(ZIP64_EXTRA_TAG, extraOffset);
    header.writeUInt16LE(16, extraOffset + 2);
    header.writeBigUInt64LE(uncompressedSize, extraOffset + 4);
    header.writeBigUInt64LE(compressedSize, extraOffset + 12);
  }
  return header;
}

/**
 * Deterministic, single-pass synchronous ZIP writer with ZIP64 support and smart
 * Stored/Deflated entry selection.
 */
export class ZipArchiveWriter {
  private readonly fd: number;
  private readonly entries: CentralDirectoryRecord[] = [];
  private offset = 0n;
  private closed = false;

  public constructor(archivePath: string) {
    this.fd = fs.openSync(
      archivePath,
      fs.constants.O_CREAT | fs.constants.O_EXCL | fs.constants.O_RDWR,
      0o600,
    );
  }

  /**
   * Writes a buffered entry, compressing with raw deflate when `attemptDeflate` is true
   * and deflate produces strictly fewer bytes than Stored.
   */
  public writeBufferedEntry(
    entryPath: string,
    rawBytes: Buffer,
    crc32: number,
    attemptDeflate: boolean,
  ): void {
    const nameBytes = encodeEntryName(entryPath);
    let method = METHOD_STORED;
    let payload = rawBytes;
    if (attemptDeflate && rawBytes.length > ZIP_DEFLATE_MIN_BYTES) {
      let compressible = true;
      if (rawBytes.length > 64 * 1024) {
        const probeLen = 8 * 1024;
        const probe = zlib.deflateRawSync(rawBytes.subarray(0, probeLen), { level: 1 });
        if (probe.length >= Math.floor(probeLen * 0.95)) {
          compressible = false;
        }
      }
      if (compressible) {
        const deflated = zlib.deflateRawSync(rawBytes, { level: 6 });
        if (deflated.length < rawBytes.length) {
          method = METHOD_DEFLATED;
          payload = deflated;
        }
      }
    }

    const uncompressedSize = BigInt(rawBytes.length);
    const compressedSize = BigInt(payload.length);
    const useZip64 = uncompressedSize >= U32_MAX_BIGINT || compressedSize >= U32_MAX_BIGINT;
    const localHeaderOffset = this.offset;

    const header = buildLocalFileHeader(
      nameBytes,
      method,
      crc32,
      compressedSize,
      uncompressedSize,
      useZip64,
    );
    writeAllSync(this.fd, header);
    if (payload.length > 0) {
      writeAllSync(this.fd, payload);
    }
    this.offset += BigInt(header.length) + compressedSize;

    this.entries.push({
      nameBytes,
      method,
      crc32,
      compressedSize,
      uncompressedSize,
      localHeaderOffset,
    });
  }

  /**
   * Streams an entry uncompressed (`Stored`) in caller-supplied chunks without holding
   * the full payload in memory, patching the Local File Header once complete.
   */
  public beginStoredStreamEntry(
    entryPath: string,
    expectedSize: bigint,
  ): {
    writeChunk(chunk: Buffer): void;
    finish(crc32: number, actualSize: bigint): void;
  } {
    const nameBytes = encodeEntryName(entryPath);
    const useZip64 = expectedSize >= U32_MAX_BIGINT;
    const localHeaderOffset = this.offset;

    const placeholderHeader = buildLocalFileHeader(
      nameBytes,
      METHOD_STORED,
      0,
      expectedSize,
      expectedSize,
      useZip64,
    );
    writeAllSync(this.fd, placeholderHeader);
    this.offset += BigInt(placeholderHeader.length);

    let streamedBytes = 0n;
    return {
      writeChunk: (chunk: Buffer): void => {
        if (chunk.length === 0) {
          return;
        }
        writeAllSync(this.fd, chunk);
        streamedBytes += BigInt(chunk.length);
        this.offset += BigInt(chunk.length);
      },
      finish: (crc32: number, actualSize: bigint): void => {
        if (streamedBytes !== actualSize || actualSize !== expectedSize) {
          throw new Error(`ZIP streamed entry size mismatch for ${entryPath}`);
        }
        const finalHeader = buildLocalFileHeader(
          nameBytes,
          METHOD_STORED,
          crc32,
          actualSize,
          actualSize,
          useZip64,
        );
        writeAllAtSync(this.fd, finalHeader, localHeaderOffset);
        this.entries.push({
          nameBytes,
          method: METHOD_STORED,
          crc32,
          compressedSize: actualSize,
          uncompressedSize: actualSize,
          localHeaderOffset,
        });
      },
    };
  }

  /** Writes the Central Directory, optional ZIP64 EOCD/Locator, and EOCD, then closes the fd. */
  public finish(): void {
    if (this.closed) {
      return;
    }
    try {
      const cdStartOffset = this.offset;
      for (const entry of this.entries) {
        const needUncompressed64 = entry.uncompressedSize >= U32_MAX_BIGINT;
        const needCompressed64 = entry.compressedSize >= U32_MAX_BIGINT;
        const needOffset64 = entry.localHeaderOffset >= U32_MAX_BIGINT;
        const extraFieldsCount =
          (needUncompressed64 ? 1 : 0) + (needCompressed64 ? 1 : 0) + (needOffset64 ? 1 : 0);
        const extraLen = extraFieldsCount > 0 ? 4 + extraFieldsCount * 8 : 0;
        const versionNeeded = extraFieldsCount > 0 ? VERSION_NEEDED_ZIP64 : VERSION_NEEDED_DEFLATE;

        const record = Buffer.allocUnsafe(46 + entry.nameBytes.length + extraLen);
        record.writeUInt32LE(CENTRAL_DIRECTORY_HEADER_SIGNATURE, 0);
        record.writeUInt16LE(VERSION_MADE_BY_UNIX_PREFIX | versionNeeded, 4);
        record.writeUInt16LE(versionNeeded, 6);
        record.writeUInt16LE(UTF8_GENERAL_PURPOSE_FLAG, 8);
        record.writeUInt16LE(entry.method, 10);
        record.writeUInt16LE(FIXED_DOS_TIME, 12);
        record.writeUInt16LE(FIXED_DOS_DATE, 14);
        record.writeUInt32LE(entry.crc32 >>> 0, 16);
        record.writeUInt32LE(needCompressed64 ? U32_MAX : Number(entry.compressedSize), 20);
        record.writeUInt32LE(needUncompressed64 ? U32_MAX : Number(entry.uncompressedSize), 24);
        record.writeUInt16LE(entry.nameBytes.length, 28);
        record.writeUInt16LE(extraLen, 30);
        record.writeUInt16LE(0, 32); // comment length
        record.writeUInt16LE(0, 34); // disk number start
        record.writeUInt16LE(0, 36); // internal file attrs
        record.writeUInt32LE(UNIX_REGULAR_FILE_ATTRS, 38);
        record.writeUInt32LE(needOffset64 ? U32_MAX : Number(entry.localHeaderOffset), 42);
        entry.nameBytes.copy(record, 46);

        if (extraFieldsCount > 0) {
          let cursor = 46 + entry.nameBytes.length;
          record.writeUInt16LE(ZIP64_EXTRA_TAG, cursor);
          record.writeUInt16LE(extraFieldsCount * 8, cursor + 2);
          cursor += 4;
          if (needUncompressed64) {
            record.writeBigUInt64LE(entry.uncompressedSize, cursor);
            cursor += 8;
          }
          if (needCompressed64) {
            record.writeBigUInt64LE(entry.compressedSize, cursor);
            cursor += 8;
          }
          if (needOffset64) {
            record.writeBigUInt64LE(entry.localHeaderOffset, cursor);
          }
        }

        writeAllSync(this.fd, record);
        this.offset += BigInt(record.length);
      }

      const cdSize = this.offset - cdStartOffset;
      const entryCount = BigInt(this.entries.length);
      const needsZip64Eocd =
        this.entries.length >= U16_MAX ||
        cdSize >= U32_MAX_BIGINT ||
        cdStartOffset >= U32_MAX_BIGINT;

      if (needsZip64Eocd) {
        const zip64EocdOffset = this.offset;
        const zip64Eocd = Buffer.allocUnsafe(56);
        zip64Eocd.writeUInt32LE(ZIP64_EOCD_SIGNATURE, 0);
        zip64Eocd.writeBigUInt64LE(44n, 4);
        zip64Eocd.writeUInt16LE(VERSION_MADE_BY_UNIX_PREFIX | VERSION_NEEDED_ZIP64, 12);
        zip64Eocd.writeUInt16LE(VERSION_NEEDED_ZIP64, 14);
        zip64Eocd.writeUInt32LE(0, 16); // disk number
        zip64Eocd.writeUInt32LE(0, 20); // cd start disk
        zip64Eocd.writeBigUInt64LE(entryCount, 24);
        zip64Eocd.writeBigUInt64LE(entryCount, 32);
        zip64Eocd.writeBigUInt64LE(cdSize, 40);
        zip64Eocd.writeBigUInt64LE(cdStartOffset, 48);
        writeAllSync(this.fd, zip64Eocd);
        this.offset += 56n;

        const locator = Buffer.allocUnsafe(20);
        locator.writeUInt32LE(ZIP64_EOCD_LOCATOR_SIGNATURE, 0);
        locator.writeUInt32LE(0, 4); // disk with zip64 eocd
        locator.writeBigUInt64LE(zip64EocdOffset, 8);
        locator.writeUInt32LE(1, 16); // total disks
        writeAllSync(this.fd, locator);
        this.offset += 20n;
      }

      const eocd = Buffer.allocUnsafe(22);
      eocd.writeUInt32LE(EOCD_SIGNATURE, 0);
      eocd.writeUInt16LE(0, 4); // disk number
      eocd.writeUInt16LE(0, 6); // cd start disk
      eocd.writeUInt16LE(Math.min(this.entries.length, U16_MAX), 8);
      eocd.writeUInt16LE(Math.min(this.entries.length, U16_MAX), 10);
      eocd.writeUInt32LE(cdSize >= U32_MAX_BIGINT ? U32_MAX : Number(cdSize), 12);
      eocd.writeUInt32LE(cdStartOffset >= U32_MAX_BIGINT ? U32_MAX : Number(cdStartOffset), 16);
      eocd.writeUInt16LE(0, 20); // comment length
      writeAllSync(this.fd, eocd);
      this.offset += 22n;
    } finally {
      this.close();
    }
  }

  public close(): void {
    if (!this.closed) {
      this.closed = true;
      fs.closeSync(this.fd);
    }
  }
}

function encodeEntryName(entryPath: string): Buffer {
  const nameBytes = Buffer.from(entryPath, "utf8");
  if (nameBytes.length === 0 || nameBytes.length > U16_MAX) {
    throw new Error(`Invalid ZIP entry name length for ${entryPath}`);
  }
  return nameBytes;
}
