import { readFileSync } from "node:fs";
import { inflateRawSync } from "node:zlib";

export interface ParsedZipEntry {
  readonly name: string;
  readonly method: number;
  readonly crc32: number;
  readonly compressedSize: number;
  readonly uncompressedSize: number;
  readonly localHeaderOffset: number;
  readonly data: Buffer;
}

/**
 * Minimal synchronous ZIP reader for synthesis tests.
 * Reads the Central Directory and returns entries in archive order.
 */
export function readZipEntries(zipPath: string): ParsedZipEntry[] {
  const bytes = readFileSync(zipPath);
  let eocdOffset = -1;
  const minOffset = Math.max(0, bytes.length - 65557);
  for (let offset = bytes.length - 22; offset >= minOffset; offset--) {
    if (bytes.readUInt32LE(offset) === 0x06054b50) {
      eocdOffset = offset;
      break;
    }
  }
  if (eocdOffset < 0) {
    throw new Error(`Invalid ZIP archive (missing EOCD): ${zipPath}`);
  }
  const cdCount = bytes.readUInt16LE(eocdOffset + 10);
  const cdOffset = bytes.readUInt32LE(eocdOffset + 16);
  const entries: ParsedZipEntry[] = [];
  let cursor = cdOffset;
  for (let index = 0; index < cdCount; index++) {
    if (bytes.readUInt32LE(cursor) !== 0x02014b50) {
      throw new Error(`Invalid Central Directory entry signature in ${zipPath}`);
    }
    const method = bytes.readUInt16LE(cursor + 10);
    const crc32 = bytes.readUInt32LE(cursor + 16);
    const compressedSize = bytes.readUInt32LE(cursor + 20);
    const uncompressedSize = bytes.readUInt32LE(cursor + 24);
    const nameLen = bytes.readUInt16LE(cursor + 28);
    const extraLen = bytes.readUInt16LE(cursor + 30);
    const commentLen = bytes.readUInt16LE(cursor + 32);
    const localHeaderOffset = bytes.readUInt32LE(cursor + 42);
    const name = bytes.subarray(cursor + 46, cursor + 46 + nameLen).toString("utf8");
    cursor += 46 + nameLen + extraLen + commentLen;

    if (bytes.readUInt32LE(localHeaderOffset) !== 0x04034b50) {
      throw new Error(`Invalid Local File Header signature for ${name} in ${zipPath}`);
    }
    const localNameLen = bytes.readUInt16LE(localHeaderOffset + 26);
    const localExtraLen = bytes.readUInt16LE(localHeaderOffset + 28);
    const dataStart = localHeaderOffset + 30 + localNameLen + localExtraLen;
    const raw = bytes.subarray(dataStart, dataStart + compressedSize);
    const data =
      method === 0
        ? Buffer.from(raw)
        : method === 8
          ? inflateRawSync(raw)
          : (() => {
              throw new Error(`Unsupported ZIP method ${method} for ${name}`);
            })();

    entries.push({
      name,
      method,
      crc32,
      compressedSize,
      uncompressedSize,
      localHeaderOffset,
      data,
    });
  }
  return entries;
}

export function readZipEntryText(zipPath: string, entryName: string): string | undefined {
  const entry = readZipEntries(zipPath).find((candidate) => candidate.name === entryName);
  return entry?.data.toString("utf8");
}

export function readZipEntryBuffer(zipPath: string, entryName: string): Buffer | undefined {
  const entry = readZipEntries(zipPath).find((candidate) => candidate.name === entryName);
  return entry?.data;
}
