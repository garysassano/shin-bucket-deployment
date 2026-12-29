import { type Hash, createHash } from "node:crypto";
import * as fs from "node:fs";
import { tmpdir } from "node:os";
import { join, relative, resolve } from "node:path";
import type { IBucket } from "aws-cdk-lib/aws-s3";
import { Asset, type AssetOptions } from "aws-cdk-lib/aws-s3-assets";
import {
  Source as CdkSource,
  type DeploymentSourceContext,
  type ISource,
  type SourceConfig,
  type SourceDataOptions,
} from "aws-cdk-lib/aws-s3-deployment";
import {
  AssetHashType,
  AssetStaging,
  BundlingOutput,
  FileAssetPackaging,
  IgnoreMode,
  IgnoreStrategy,
  Names,
  Stack,
  Token,
} from "aws-cdk-lib/core";
import { DISABLE_ASSET_STAGING_CONTEXT } from "aws-cdk-lib/cx-api";
import type { Construct } from "constructs";
import { ValidationError } from "./errors";
import { normalizeSingletonValue } from "./stable-json";
import { ZipArchiveWriter, shouldAttemptDeflate, updateCrc32 } from "./zip-writer";

const CATALOG_PATH = ".shin/catalog.v1.json";
const RESERVED_CATALOG_PATHS = new Set([CATALOG_PATH, ".shin/catalog.v2.json"]);
const CATALOG_VERSION = 1;
const CATALOG_MAX_BYTES = 64 * 1024 * 1024;
const FILE_READ_BYTES = 64 * 1024;
const TEMP_DIRECTORY_PREFIX = "shin-bucket-deployment-catalog-";
const ASSET_HASH_SALT_CONTEXT_KEY = "@aws-cdk/core:assetHashSalt";

// Each bind rematerializes its cataloged archive. A deterministic staging
// path and asset hash let CDK reuse subsequent AssetStaging work. Process-scoped
// paths prevent concurrent synthesizers from wiping one another's directories.
const nextCatalogedAssetIds = new WeakMap<Construct, number>();

interface CatalogedSourceFileSystem {
  readonly readSync: typeof fs.readSync;
  readonly rmSync: typeof fs.rmSync;
}

let catalogedSourceFileSystem: CatalogedSourceFileSystem = {
  readSync: fs.readSync,
  rmSync: fs.rmSync,
};

interface TrustedSourceCatalog {
  readonly Version: 1;
  readonly Sha256: string;
}

const trustedSourceCatalogs = new WeakMap<SourceConfig, TrustedSourceCatalog>();

/** @internal */
export function trustedSourceCatalog(config: SourceConfig): TrustedSourceCatalog | undefined {
  return trustedSourceCatalogs.get(config);
}

/** @internal */
export function overrideCatalogedSourceFileSystemForTesting(
  overrides: Partial<CatalogedSourceFileSystem>,
): () => void {
  const previous = catalogedSourceFileSystem;
  catalogedSourceFileSystem = { ...catalogedSourceFileSystem, ...overrides };
  return () => {
    catalogedSourceFileSystem = previous;
  };
}

type CatalogedOptions = Omit<AssetOptions, "followSymlinks"> & {
  /**
   * Include and authenticate the embedded `.shin/catalog.v1.json` optimization catalog.
   * @default true
   */
  readonly embeddedCatalog?: true;
  readonly followSymlinks?: never;
};

type UpstreamAssetOptions = AssetOptions & {
  /**
   * Delegate the asset directly to the upstream CDK asset implementation.
   */
  readonly embeddedCatalog: false;
};

export type CatalogedAssetOptions = CatalogedOptions | UpstreamAssetOptions;

/**
 * Deployment source helpers compatible with `aws-cdk-lib/aws-s3-deployment`.
 *
 * Bucket, data, JSON, and YAML sources delegate directly to CDK. Directory
 * assets additionally use Shin's authenticated catalog by default; any
 * upstream `ISource` can still be passed to `ShinBucketDeployment` without
 * using this class.
 */
export class Source {
  /**
   * Use a ZIP archive already stored in S3.
   *
   * The source delegates to CDK and does not claim an authenticated Shin
   * catalog. Ensure the provider role can read the source bucket and its KMS
   * key, when applicable.
   *
   * @param bucket Bucket containing the source ZIP.
   * @param zipObjectKey Object key of the source ZIP.
   */
  public static bucket(bucket: IBucket, zipObjectKey: string): ISource {
    return CdkSource.bucket(bucket, zipObjectKey);
  }

  /**
   * Use a local directory or ZIP archive as a deployment source.
   *
   * Local directories include an authenticated `.shin/catalog.v1.json` by
   * default. Cataloged packaging requires CDK asset staging, rejects symlinks
   * and non-regular files, and changes the staged
   * ZIP bytes compared with upstream packaging. By default Shin derives a
   * collision-resistant custom asset identity during the catalog file read,
   * avoiding a second content fingerprint pass. A caller-supplied `assetHash`
   * is supported with an omitted `assetHashType` or `AssetHashType.CUSTOM`;
   * other hash modes are rejected for cataloged directories. The caller must
   * change a custom hash whenever packaged content changes. Shin does not add
   * a content-derived identity when a custom hash is supplied, so reusing one
   * can reuse an old staged asset.
   *
   * With `bundling`, CDK stages the bundled directory first. Shin packages
   * the output as emitted, without reapplying input filters. Use
   * `BundlingOutput.NOT_ARCHIVED` to deploy a single ZIP as a file.
   *
   * Pass `embeddedCatalog:false` for pre-archived bundles, other CDK hash
   * modes or symlink handling. This source remains deployable
   * but cannot use trusted catalog skips. Local ZIP files always delegate to
   * CDK without adding an authenticated catalog and must come from a trusted
   * producer.
   *
   * @param path Path to a local directory or ZIP archive.
   * @param options Asset and authenticated-catalog options.
   */
  public static asset(path: string, options?: CatalogedAssetOptions): ISource {
    if (options?.embeddedCatalog === false) {
      const { embeddedCatalog: _, ...assetOptions } = options;
      return CdkSource.asset(path, assetOptions);
    }

    return {
      bind(scope: Construct, context?: DeploymentSourceContext): SourceConfig {
        if (!context) {
          throw new ValidationError(
            "ShinBucketDeploymentCatalogedSourceContext",
            "Use Source.asset() through ShinBucketDeployment.sources or addSource(); binding a cataloged asset directly requires a deployment source context.",
            scope,
          );
        }

        const sourcePath = resolve(path);
        if (!fs.existsSync(sourcePath)) {
          throw new ValidationError(
            "ShinBucketDeploymentCatalogedSourceMissing",
            `Asset path does not exist: ${sourcePath}`,
            scope,
          );
        }

        validateCatalogedOptions(scope, options);
        const sourceStat = fs.lstatSync(sourcePath);
        if (sourceStat.isSymbolicLink()) {
          throw new ValidationError(
            "ShinBucketDeploymentCatalogedSourceSymlink",
            `Cataloged Source.asset does not support symbolic links: ${sourcePath}`,
            scope,
          );
        }
        if (!sourceStat.isDirectory()) {
          if (!sourceStat.isFile()) {
            throw new ValidationError(
              "ShinBucketDeploymentCatalogedSourceRegularFile",
              `Cataloged Source.asset requires a directory or regular ZIP file: ${sourcePath}`,
              scope,
            );
          }
          const { embeddedCatalog: _, ...assetOptions } = options ?? {};
          return CdkSource.asset(path, assetOptions).bind(scope, context);
        }

        if (scope.node.tryGetContext(DISABLE_ASSET_STAGING_CONTEXT)) {
          throw new ValidationError(
            "ShinBucketDeploymentCatalogedSourceRequiresAssetStaging",
            `Cataloged Source.asset requires CDK asset staging; remove the ${DISABLE_ASSET_STAGING_CONTEXT} context setting or pass embeddedCatalog:false.`,
            scope,
          );
        }

        validateCatalogedDirectoryHashOptions(scope, options);
        const assetId = nextCatalogedAssetId(scope);
        let inputDirectory = sourcePath;
        let catalogOptions = options;
        if (options?.bundling) {
          // CDK returns the raw input directory for stacks excluded by the CLI.
          // Let CDK produce its placeholder, without authenticating those files.
          if (!Stack.of(scope).bundlingRequired) {
            const { embeddedCatalog: _, ...assetOptions } = options;
            return CdkSource.asset(path, assetOptions).bind(scope, context);
          }
          const staged = new AssetStaging(scope, `CatalogedBundle${assetId}`, {
            sourcePath,
            bundling: options.bundling,
            assetHashType: AssetHashType.OUTPUT,
            // CDK's staging cache serializes options, dropping local callbacks.
            extraHash: options.bundling.local ? `${Names.uniqueId(scope)}-${assetId}` : undefined,
          });
          if (staged.packaging !== FileAssetPackaging.ZIP_DIRECTORY) {
            throw new ValidationError(
              "ShinBucketDeploymentCatalogedSourceBundling",
              "Cataloged Source.asset bundling produced an archive. Use BundlingOutput.NOT_ARCHIVED to include it as a file or embeddedCatalog:false to deploy its contents.",
              scope,
            );
          }
          inputDirectory = staged.absoluteStagedPath;
          const { exclude: _exclude, ignoreMode: _ignoreMode, ...outputOptions } = options;
          catalogOptions = outputOptions;
        }
        const stagingDirectory = catalogedSourceStagingDirectory(sourcePath, options);
        // Remove the staging directory before rewalking and hashing the source,
        // so removed or renamed files cannot survive the new materialization.
        catalogedSourceFileSystem.rmSync(stagingDirectory, { recursive: true, force: true });
        let materialized: MaterializedArchive;
        let asset: Asset;
        try {
          materialized = materializeCatalogedArchive(
            inputDirectory,
            stagingDirectory,
            catalogOptions,
            scope.node.tryGetContext(ASSET_HASH_SALT_CONTEXT_KEY),
          );
          asset = new Asset(scope, `CatalogedAsset${assetId}`, {
            path: materialized.archivePath,
            assetHash: options?.assetHash ?? materialized.assetIdentity,
            assetHashType: AssetHashType.CUSTOM,
            readers: options?.readers,
            deployTime: options?.deployTime,
            sourceKMSKey: options?.sourceKMSKey,
            displayName: options?.displayName,
          });
          validateSnapshots(materialized.snapshots);
        } catch (error) {
          try {
            catalogedSourceFileSystem.rmSync(stagingDirectory, { recursive: true, force: true });
          } catch (cleanupError) {
            throw new AggregateError(
              [error, cleanupError],
              "Cataloged asset staging and cleanup both failed.",
            );
          }
          throw error;
        }
        catalogedSourceFileSystem.rmSync(stagingDirectory, { recursive: true, force: true });
        asset.grantRead(context.handlerRole);
        const config: SourceConfig = {
          bucket: asset.bucket,
          zipObjectKey: asset.s3ObjectKey,
        };
        trustedSourceCatalogs.set(
          config,
          Object.freeze({
            Version: CATALOG_VERSION,
            Sha256: materialized.catalogSha256,
          }),
        );
        return config;
      },
    };
  }

  /**
   * Deploy one UTF-8 string object, including deploy-time CDK token values.
   *
   * Deploy-time values are substituted as plain text. With
   * `{ jsonEscape: true }` each value is JSON-escaped instead: a string token
   * belongs inside quotes the content already provides, and a list token
   * (`Token.asString(list)`) becomes a complete JSON array. Prefer
   * `Source.jsonData()` or `Source.yamlData()` for structured content.
   *
   * @param objectKey Destination key relative to `destination.keyPrefix`.
   * @param data Object contents.
   * @param options Deploy-time value encoding options.
   */
  public static data(objectKey: string, data: string, options?: SourceDataOptions): ISource {
    return CdkSource.data(objectKey, data, options);
  }

  /**
   * Serialize and deploy one JSON object, including deploy-time CDK token values.
   *
   * Every deploy-time value is JSON-escaped for the position it takes: a
   * string token as the contents of a JSON string, and a list or other token
   * as a complete JSON value, so a value containing quotes or newlines cannot
   * change the document's structure. CloudFormation delivers scalars inside
   * lists and maps as strings, so a list of port numbers deploys as
   * `["80", "443"]`.
   *
   * Unlike upstream `Source.jsonData()`, there is no option to turn escaping
   * off; pass the upstream source directly for that legacy behavior.
   *
   * @param objectKey Destination key relative to `destination.keyPrefix`.
   * @param obj JSON-serializable value.
   */
  public static jsonData(objectKey: string, obj: unknown): ISource {
    return CdkSource.jsonData(objectKey, obj);
  }

  /**
   * Serialize and deploy one YAML object, including deploy-time CDK token values.
   *
   * A string token deploys as a plain scalar when its value is a simple
   * identifier and as a double-quoted scalar otherwise; list and other tokens
   * deploy as JSON flow values, which YAML accepts. A deploy-time value used
   * as a mapping key is rejected at synthesis, because it would be
   * substituted without escaping and could change the document's structure.
   *
   * @param objectKey Destination key relative to `destination.keyPrefix`.
   * @param obj JSON-serializable value to format as YAML.
   */
  public static yamlData(objectKey: string, obj: unknown): ISource {
    return {
      bind(scope: Construct, context?: DeploymentSourceContext): SourceConfig {
        const tokenKey = findTokenKey(obj, "$");
        if (tokenKey !== undefined) {
          throw new ValidationError(
            "ShinBucketDeploymentYamlTokenKey",
            `Source.yamlData(${JSON.stringify(objectKey)}) uses a deploy-time value as a mapping key at ${tokenKey}; keys are substituted without escaping, so use a literal key.`,
            scope,
          );
        }
        return CdkSource.yamlData(objectKey, obj).bind(scope, context);
      },
    };
  }

  private constructor() {}
}

/**
 * Path of the first mapping key that is an unresolved token, descending
 * through arrays and plain objects but not into token values themselves.
 */
function findTokenKey(value: unknown, path: string): string | undefined {
  if (value === null || typeof value !== "object" || Token.isUnresolved(value)) {
    return undefined;
  }
  if (Array.isArray(value)) {
    for (const [index, item] of value.entries()) {
      const found = findTokenKey(item, `${path}[${index}]`);
      if (found !== undefined) {
        return found;
      }
    }
    return undefined;
  }
  for (const [key, item] of Object.entries(value)) {
    if (Token.isUnresolved(key)) {
      return `${path}[${JSON.stringify(key)}]`;
    }
    const found = findTokenKey(item, `${path}.${key}`);
    if (found !== undefined) {
      return found;
    }
  }
  return undefined;
}

interface CatalogEntry {
  readonly path: string;
  readonly size: number;
  readonly md5: string;
}

interface SourceFile {
  readonly absolutePath: string;
  readonly catalogPath: string;
}

interface StableFileMetadata {
  readonly dev: bigint;
  readonly ino: bigint;
  readonly mode: bigint;
  readonly size: bigint;
  readonly mtimeNs: bigint;
}

interface FileSnapshot {
  readonly sourcePath: string;
  readonly source: StableFileMetadata;
}

interface MaterializedArchive {
  readonly archivePath: string;
  readonly catalogSha256: string;
  readonly assetIdentity?: string;
  readonly snapshots: FileSnapshot[];
}

function validateCatalogedOptions(scope: Construct, options?: CatalogedOptions): void {
  const runtimeOptions = options as AssetOptions | undefined;
  if (
    runtimeOptions?.bundling?.outputType === BundlingOutput.ARCHIVED ||
    runtimeOptions?.bundling?.outputType === BundlingOutput.SINGLE_FILE
  ) {
    throw new ValidationError(
      "ShinBucketDeploymentCatalogedSourceBundling",
      "Cataloged Source.asset bundling requires directory output. Use embeddedCatalog:false for archived or single-file output.",
      scope,
    );
  }
  if (runtimeOptions?.followSymlinks !== undefined) {
    throw new ValidationError(
      "ShinBucketDeploymentCatalogedSourceFollowSymlinks",
      "Cataloged Source.asset does not support followSymlinks; pass embeddedCatalog:false to use CDK symlink handling.",
      scope,
    );
  }
}

function validateCatalogedDirectoryHashOptions(scope: Construct, options?: CatalogedOptions): void {
  const runtimeOptions = options as AssetOptions | undefined;
  if (
    runtimeOptions?.assetHashType !== undefined &&
    runtimeOptions.assetHashType !== AssetHashType.CUSTOM
  ) {
    throw new ValidationError(
      "ShinBucketDeploymentCatalogedSourceHashType",
      "Cataloged directory assets derive a collision-resistant custom identity; omit assetHashType, provide assetHash with AssetHashType.CUSTOM, or pass embeddedCatalog:false to use another CDK hash mode.",
      scope,
    );
  }
  if (
    runtimeOptions?.assetHashType === AssetHashType.CUSTOM &&
    runtimeOptions.assetHash === undefined
  ) {
    throw new ValidationError(
      "ShinBucketDeploymentCatalogedSourceHashType",
      "Cataloged Source.asset requires assetHash when assetHashType is AssetHashType.CUSTOM.",
      scope,
    );
  }
}

function materializeCatalogedArchive(
  sourcePath: string,
  tempDir: string,
  options?: CatalogedOptions,
  assetHashSalt?: unknown,
): MaterializedArchive {
  fs.mkdirSync(tempDir, { recursive: true, mode: 0o700 });
  const archivePath = join(tempDir, "asset.zip");
  const files = collectAssetFiles(sourcePath, options);
  const readBuffer = Buffer.allocUnsafe(FILE_READ_BYTES);
  const catalogEntries: CatalogEntry[] = [];
  const snapshots: FileSnapshot[] = [];
  const assetIdentity =
    options?.assetHash === undefined
      ? createCatalogedAssetIdentity(options, assetHashSalt)
      : undefined;

  const writer = new ZipArchiveWriter(archivePath);
  let catalogSha256: string;
  try {
    for (const file of files) {
      const sourceBefore = requireRegularFile(file.absolutePath, "source");
      if (sourceBefore.size > BigInt(Number.MAX_SAFE_INTEGER)) {
        throw new Error(
          `Cataloged Source.asset file is too large to represent safely: ${file.absolutePath}`,
        );
      }

      const { bytes, md5, sha256 } = writeSourceFileEntry(
        writer,
        file.absolutePath,
        file.catalogPath,
        sourceBefore,
        readBuffer,
        assetIdentity !== undefined,
      );

      const sourceAfter = requireRegularFile(file.absolutePath, "source");
      requireUnchanged(file.absolutePath, sourceBefore, sourceAfter);
      if (bytes !== sourceAfter.size) {
        throw new Error(
          `Cataloged Source.asset file size changed while hashing: ${file.absolutePath}`,
        );
      }

      if (assetIdentity !== undefined && sha256 !== undefined) {
        updateCatalogedAssetIdentityFile(assetIdentity, file.catalogPath, bytes, sha256);
      }
      catalogEntries.push({ path: file.catalogPath, size: Number(bytes), md5 });
      snapshots.push({
        sourcePath: file.absolutePath,
        source: sourceAfter,
      });
    }

    // Write `.shin/catalog.v1.json` as the VERY LAST entry right before the Central
    // Directory so Lambda's single 512 KiB suffix-range GET captures EOCD, Central
    // Directory, and the authenticated catalog in one round trip.
    catalogSha256 = writeCatalogEntry(writer, catalogEntries, assetIdentity);
    writer.finish();
  } catch (error) {
    writer.close();
    throw error;
  }

  return {
    archivePath,
    catalogSha256,
    assetIdentity: assetIdentity?.digest("hex"),
    snapshots,
  };
}

function collectAssetFiles(sourcePath: string, options?: CatalogedOptions): SourceFile[] {
  const ignore = IgnoreStrategy.fromCopyOptions(options ?? {}, sourcePath);
  const result: SourceFile[] = [];
  const normalizedPaths = new Map<string, string>();

  // Iterative walk: recursion depth would otherwise track directory nesting
  // depth, which is unbounded for adversarial or generated trees.
  const pendingDirectories: string[] = [sourcePath];
  while (pendingDirectories.length > 0) {
    const directory = pendingDirectories.pop() as string;
    const names = fs.readdirSync(directory).sort(compareCodeUnits);
    for (const name of names) {
      const absolutePath = join(directory, name);
      const stat = fs.lstatSync(absolutePath);
      if (stat.isDirectory()) {
        if (!ignore.completelyIgnores(absolutePath)) {
          pendingDirectories.push(absolutePath);
        }
        continue;
      }
      if (ignore.ignores(absolutePath)) {
        continue;
      }
      if (stat.isSymbolicLink()) {
        throw new Error(`Cataloged Source.asset does not support symbolic links: ${absolutePath}`);
      }
      if (!stat.isFile()) {
        throw new Error(`Cataloged Source.asset only supports regular files: ${absolutePath}`);
      }

      const catalogPath = normalizeCatalogPath(relative(sourcePath, absolutePath));
      if (RESERVED_CATALOG_PATHS.has(catalogPath)) {
        throw new Error(`Cataloged Source.asset input uses reserved metadata path: ${catalogPath}`);
      }
      const collision = normalizedPaths.get(catalogPath);
      if (collision !== undefined) {
        throw new Error(
          `Cataloged Source.asset paths normalize to the same entry: ${collision} and ${absolutePath}`,
        );
      }
      normalizedPaths.set(catalogPath, absolutePath);
      result.push({ absolutePath, catalogPath });
    }
  }

  result.sort((left, right) => compareCodeUnits(left.catalogPath, right.catalogPath));
  return result;
}

function normalizeCatalogPath(path: string): string {
  const normalized = path.replaceAll("\\", "/");
  const parts: string[] = [];
  for (const part of normalized.split("/")) {
    if (part === "" || part === ".") {
      continue;
    }
    if (part === "..") {
      throw new Error(`Invalid asset path for catalog entry: ${path}`);
    }
    parts.push(part);
  }
  if (parts.length === 0) {
    throw new Error(`Invalid empty asset path for catalog entry: ${path}`);
  }
  return parts.join("/");
}

function writeSourceFileEntry(
  writer: ZipArchiveWriter,
  absolutePath: string,
  catalogPath: string,
  expected: StableFileMetadata,
  readBuffer: Buffer,
  includeSha256: boolean,
): { bytes: bigint; md5: string; sha256?: Buffer } {
  const md5 = createHash("md5");
  const sha256 = includeSha256 ? createHash("sha256") : undefined;
  const attemptDeflate = shouldAttemptDeflate(catalogPath, expected.size);
  const fd = fs.openSync(absolutePath, fs.constants.O_RDONLY);
  let bytes = 0n;
  let crc32 = 0;

  try {
    const fdStatBefore = fs.fstatSync(fd, { bigint: true });
    if (!fdStatBefore.isFile()) {
      throw new Error(`Cataloged Source.asset source is not a regular file: ${absolutePath}`);
    }
    requireUnchanged(absolutePath, expected, stableMetadata(fdStatBefore));

    if (attemptDeflate) {
      const expectedLen = Number(expected.size);
      const rawBuffer = Buffer.allocUnsafe(expectedLen);
      let cursor = 0;
      for (;;) {
        const read = catalogedSourceFileSystem.readSync(fd, readBuffer, 0, readBuffer.length, null);
        if (read === 0) {
          break;
        }
        if (cursor + read > expectedLen) {
          throw new Error(
            `Cataloged Source.asset file size changed while hashing: ${absolutePath}`,
          );
        }
        const bytesRead = readBuffer.subarray(0, read);
        bytesRead.copy(rawBuffer, cursor);
        cursor += read;
        crc32 = updateCrc32(bytesRead, crc32);
        md5.update(bytesRead);
        sha256?.update(bytesRead);
        bytes += BigInt(read);
      }
      if (bytes !== expected.size) {
        throw new Error(`Cataloged Source.asset file size changed while hashing: ${absolutePath}`);
      }
      writer.writeBufferedEntry(catalogPath, rawBuffer, crc32, true);
    } else {
      const stream = writer.beginStoredStreamEntry(catalogPath, expected.size);
      for (;;) {
        const read = catalogedSourceFileSystem.readSync(fd, readBuffer, 0, readBuffer.length, null);
        if (read === 0) {
          break;
        }
        const bytesRead = readBuffer.subarray(0, read);
        bytes += BigInt(read);
        if (bytes > expected.size) {
          throw new Error(
            `Cataloged Source.asset file size changed while hashing: ${absolutePath}`,
          );
        }
        crc32 = updateCrc32(bytesRead, crc32);
        md5.update(bytesRead);
        sha256?.update(bytesRead);
        stream.writeChunk(bytesRead);
      }
      if (bytes !== expected.size) {
        throw new Error(`Cataloged Source.asset file size changed while hashing: ${absolutePath}`);
      }
      stream.finish(crc32, bytes);
    }

    const fdStatAfter = fs.fstatSync(fd, { bigint: true });
    requireUnchanged(absolutePath, expected, stableMetadata(fdStatAfter));
  } finally {
    fs.closeSync(fd);
  }

  return { bytes, md5: md5.digest("hex"), sha256: sha256?.digest() };
}

function writeCatalogEntry(
  writer: ZipArchiveWriter,
  entries: CatalogEntry[],
  assetIdentity?: Hash,
): string {
  const parts: Buffer[] = [];
  const sha256 = createHash("sha256");
  let catalogBytes = 0;
  assetIdentity?.update("catalog\0");

  const append = (value: string): void => {
    const bytes = Buffer.from(value, "utf8");
    if (catalogBytes + bytes.length > CATALOG_MAX_BYTES) {
      throw new Error(`Cataloged Source.asset catalog exceeds the ${CATALOG_MAX_BYTES} byte limit`);
    }
    parts.push(bytes);
    sha256.update(bytes);
    assetIdentity?.update(bytes);
    catalogBytes += bytes.length;
  };

  append(`{"version":${CATALOG_VERSION},"entries":[`);
  entries.forEach((entry, index) => {
    if (index > 0) {
      append(",");
    }
    append(`{"path":${JSON.stringify(entry.path)},"size":${entry.size},"md5":"${entry.md5}"}`);
  });
  append("]}");

  const payload = Buffer.concat(parts, catalogBytes);
  writer.writeBufferedEntry(CATALOG_PATH, payload, updateCrc32(payload), true);
  return sha256.digest("hex");
}

function createCatalogedAssetIdentity(options: CatalogedOptions | undefined, salt: unknown): Hash {
  const identity = createHash("sha256");
  identity.update("shin-bucket-deployment/cataloged-asset/v2\0");
  updateLengthPrefixedIdentityBytes(
    identity,
    Buffer.from(
      JSON.stringify({
        catalogVersion: CATALOG_VERSION,
        exclude: options?.exclude ?? [],
        ignoreMode: options?.ignoreMode ?? IgnoreMode.GLOB,
        // CDK context can hold objects, which String() would reduce to "[object Object]".
        assetHashSalt: salt ? normalizeSingletonValue(salt) : null,
      }),
      "utf8",
    ),
  );
  return identity;
}

function updateCatalogedAssetIdentityFile(
  identity: Hash,
  path: string,
  bytes: bigint,
  sha256: Buffer,
): void {
  identity.update("file\0");
  updateLengthPrefixedIdentityBytes(identity, Buffer.from(path, "utf8"));
  const size = Buffer.allocUnsafe(8);
  size.writeBigUInt64BE(bytes);
  identity.update(size);
  identity.update(sha256);
}

function updateLengthPrefixedIdentityBytes(identity: Hash, bytes: Buffer): void {
  const length = Buffer.allocUnsafe(8);
  length.writeBigUInt64BE(BigInt(bytes.length));
  identity.update(length);
  identity.update(bytes);
}

function requireRegularFile(path: string, label: string): StableFileMetadata {
  const stat = fs.lstatSync(path, { bigint: true });
  if (!stat.isFile()) {
    throw new Error(`Cataloged Source.asset ${label} is not a regular file: ${path}`);
  }
  return stableMetadata(stat);
}

function stableMetadata(stat: fs.BigIntStats): StableFileMetadata {
  return {
    dev: stat.dev,
    ino: stat.ino,
    mode: stat.mode,
    size: stat.size,
    mtimeNs: stat.mtimeNs,
  };
}

function requireUnchanged(
  path: string,
  before: StableFileMetadata,
  after: StableFileMetadata,
): void {
  if (
    before.dev !== after.dev ||
    before.ino !== after.ino ||
    before.mode !== after.mode ||
    before.size !== after.size ||
    before.mtimeNs !== after.mtimeNs
  ) {
    throw new Error(`Cataloged Source.asset file changed while hashing or staging: ${path}`);
  }
}

function validateSnapshots(snapshots: FileSnapshot[]): void {
  for (const snapshot of snapshots) {
    requireUnchanged(
      snapshot.sourcePath,
      snapshot.source,
      requireRegularFile(snapshot.sourcePath, "source"),
    );
  }
}

/**
 * Deterministic staging directory for one cataloged source.
 *
 * Keyed by the resolved source path and the options that change the
 * materialized tree (`exclude`, `ignoreMode`). Each bind rewalks and hashes
 * the source at this path; CDK's process-global `AssetStaging` cache can reuse
 * later staging work when the path and hash match. Scoped to this process so
 * concurrent processes cannot interleave materialization.
 *
 * @internal
 */
export function catalogedSourceStagingDirectory(
  sourcePath: string,
  options?: CatalogedOptions,
): string {
  const key = JSON.stringify({
    sourcePath,
    exclude: options?.exclude ?? [],
    ignoreMode: options?.ignoreMode ?? IgnoreMode.GLOB,
  });
  const digest = createHash("sha256").update(key).digest("hex").slice(0, 16);
  return join(tmpdir(), `${TEMP_DIRECTORY_PREFIX}${process.pid}-${digest}`);
}

function nextCatalogedAssetId(scope: Construct): number {
  const next = (nextCatalogedAssetIds.get(scope) ?? 0) + 1;
  nextCatalogedAssetIds.set(scope, next);
  return next;
}

function compareCodeUnits(left: string, right: string): number {
  // UTF-16 code-unit ordering makes catalog serialization independent of locale.
  return left < right ? -1 : left > right ? 1 : 0;
}
