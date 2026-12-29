#!/usr/bin/env node

import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateRawSync } from "node:zlib";

const __dirname = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(__dirname, "..");
const packageName = "shin-bucket-deployment";
const expectedLibraryFiles = [
  "package/lib/cataloged-source.d.ts",
  "package/lib/cataloged-source.js",
  "package/lib/destination.js",
  "package/lib/defaults.d.ts",
  "package/lib/defaults.js",
  "package/lib/enums.d.ts",
  "package/lib/enums.js",
  "package/lib/errors.d.ts",
  "package/lib/errors.js",
  "package/lib/glob.js",
  "package/lib/iam.js",
  "package/lib/index.d.ts",
  "package/lib/index.js",
  "package/lib/local-build.d.ts",
  "package/lib/local-build.js",
  "package/lib/provider.js",
  "package/lib/shin-bucket-deployment.d.ts",
  "package/lib/shin-bucket-deployment.js",
  "package/lib/source-config.js",
  "package/lib/stable-json.js",
  "package/lib/validation.js",
  "package/lib/wire-schema-identity.js",
  "package/lib/zip-writer.js",
].sort();
const requiredFiles = [
  ...expectedLibraryFiles,
  "package/assets/bootstrap-arm64/bootstrap.zip",
  "package/assets/bootstrap-arm64/build-provenance.json",
  "package/assets/bootstrap-x86_64/bootstrap.zip",
  "package/assets/bootstrap-x86_64/build-provenance.json",
  "package/README.md",
  "package/LICENSE",
  "package/package.json",
];
const forbiddenTarballPrefixes = [
  "package/benchmarks/",
  "package/contract/",
  "package/docs/",
  "package/lib/trusted-source-catalog",
  "package/rust/",
  "package/scenarios/",
  "package/src/",
  "package/test/",
];
const forbiddenDeclarationPatterns = [/cargo-lambda-cdk/, /aws-cdk-lib\/core\/lib/];
const ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE = 0x06054b50;
const ZIP_CENTRAL_DIRECTORY_SIGNATURE = 0x02014b50;
const ZIP_LOCAL_FILE_HEADER_SIGNATURE = 0x04034b50;
const ELF_MACHINE_BY_ARCH = {
  arm64: 183,
  x86_64: 62,
};
const TARGET_BY_ARCH = {
  arm64: "aarch64-unknown-linux-gnu",
  x86_64: "x86_64-unknown-linux-gnu",
};
const SHA256_PATTERN = /^[a-f0-9]{64}$/;

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) {
      crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    cwd: options.cwd ?? repoRoot,
    env: options.env ?? process.env,
    encoding: "utf8",
    stdio: options.capture ? "pipe" : "inherit",
  });

  if (result.error) {
    throw result.error;
  }
  if (result.status !== 0) {
    const output = [result.stdout, result.stderr].filter(Boolean).join("\n");
    throw new Error(`Command failed (${result.status}): ${command} ${args.join(" ")}\n${output}`);
  }

  return result.stdout;
}

function walkFiles(root) {
  const entries = [];
  for (const entry of readdirSync(root, { withFileTypes: true })) {
    const path = join(root, entry.name);
    if (entry.isDirectory()) {
      entries.push(...walkFiles(path));
    } else {
      entries.push(path);
    }
  }
  return entries;
}

function assert(condition, message) {
  if (!condition) {
    throw new Error(message);
  }
}

function parseOptions(args) {
  let packDestination;
  let tarball;

  for (let index = 0; index < args.length; index++) {
    const arg = args[index];
    if (arg === "--") {
      continue;
    }
    if (arg === "--pack-destination") {
      const value = args[index + 1];
      assert(value && !value.startsWith("--"), "--pack-destination requires a directory path.");
      assert(packDestination === undefined, "--pack-destination may only be specified once.");
      packDestination = resolve(value);
      index++;
      continue;
    }
    if (arg === "--tarball") {
      const value = args[index + 1];
      assert(value && !value.startsWith("--"), "--tarball requires a file path.");
      assert(tarball === undefined, "--tarball may only be specified once.");
      tarball = resolve(value);
      index++;
      continue;
    }
    throw new Error(`Unknown option: ${arg}`);
  }

  assert(
    tarball === undefined || packDestination === undefined,
    "--tarball consumes a prepared package and cannot be combined with --pack-destination.",
  );
  return { packDestination, tarball };
}

function verifyDeclarations(packageRoot) {
  const declarationFiles = walkFiles(join(packageRoot, "lib")).filter((file) =>
    file.endsWith(".d.ts"),
  );
  assert(declarationFiles.length > 0, "No package declaration files were emitted.");

  for (const file of declarationFiles) {
    const contents = readFileSync(file, "utf8");
    for (const pattern of forbiddenDeclarationPatterns) {
      assert(!pattern.test(contents), `${file} contains forbidden reference ${pattern}`);
    }
    assert(!contents.includes("sourceMappingURL"), `${file} references an unpublished source map.`);
  }

  for (const file of walkFiles(join(packageRoot, "lib")).filter((entry) => entry.endsWith(".js"))) {
    const contents = readFileSync(file, "utf8");
    assert(!contents.includes("sourceMappingURL"), `${file} references an unpublished source map.`);
  }
}

function packTarball(workDir, requestedPackDir) {
  const packDir = requestedPackDir ?? join(workDir, "pack");
  assert(
    !existsSync(packDir) || readdirSync(packDir).length === 0,
    `Pack destination must be empty: ${packDir}`,
  );
  mkdirSync(packDir, { recursive: true });
  const output = run("npm", ["pack", "--pack-destination", packDir], { capture: true });
  const tarballs = readdirSync(packDir).filter((entry) => entry.endsWith(".tgz"));
  assert(
    tarballs.length === 1,
    `Expected one packed tarball, found ${tarballs.length}.\n${output}`,
  );
  return join(packDir, tarballs[0]);
}

function findEndOfCentralDirectory(archive) {
  assert(archive.length >= 22, "Bootstrap archive is too short to be a ZIP file.");
  const minimumOffset = Math.max(0, archive.length - 65_557);
  for (let offset = archive.length - 22; offset >= minimumOffset; offset--) {
    if (archive.readUInt32LE(offset) === ZIP_END_OF_CENTRAL_DIRECTORY_SIGNATURE) {
      return offset;
    }
  }
  throw new Error("Bootstrap archive is missing its ZIP end-of-central-directory record.");
}

// 1980-01-01 00:00:00, the earliest DOS timestamp. cargo-lambda stamps the
// entry with the binary's mtime, so byte-identical builds produced different
// archives and advanced stack-shared handler identities on every rebuild.
const ZIP_FIXED_DOS_TIME = 0;
const ZIP_FIXED_DOS_DATE = (1 << 5) | 1;

/**
 * Pins the single `bootstrap` entry's modification time in place, in both the
 * local-file header and the central directory. The timestamp is outside the
 * CRC and the compressed data, so the entry itself is unchanged.
 */
export function pinBootstrapArchiveTimestamp(archive) {
  const eocdOffset = findEndOfCentralDirectory(archive);
  assert(archive.readUInt16LE(eocdOffset + 10) === 1, "Bootstrap archive must have one entry.");
  const centralOffset = archive.readUInt32LE(eocdOffset + 16);
  assert(
    archive.readUInt32LE(centralOffset) === ZIP_CENTRAL_DIRECTORY_SIGNATURE,
    "Bootstrap archive has an invalid central-directory record.",
  );
  const localHeaderOffset = archive.readUInt32LE(centralOffset + 42);
  assert(
    archive.readUInt32LE(localHeaderOffset) === ZIP_LOCAL_FILE_HEADER_SIGNATURE,
    "Bootstrap archive has an invalid local-file header.",
  );
  archive.writeUInt16LE(ZIP_FIXED_DOS_TIME, centralOffset + 12);
  archive.writeUInt16LE(ZIP_FIXED_DOS_DATE, centralOffset + 14);
  archive.writeUInt16LE(ZIP_FIXED_DOS_TIME, localHeaderOffset + 10);
  archive.writeUInt16LE(ZIP_FIXED_DOS_DATE, localHeaderOffset + 12);
  return archive;
}

/**
 * Extracts the `bootstrap` entry bytes from a staged provider archive.
 *
 * This is the single ZIP-parsing implementation for provider archives: the
 * freshness gate (`bootstrap-freshness.mjs`) imports it to verify the staged
 * archive's bytes against its build provenance, so the deploy-time check and
 * the package gate cannot disagree about what the archive contains.
 */
export function readBootstrapEntry(archivePath, arch) {
  const archive = readFileSync(archivePath);
  const eocdOffset = findEndOfCentralDirectory(archive);
  assert(archive.readUInt16LE(eocdOffset + 4) === 0, `${arch} archive is split across disks.`);
  assert(archive.readUInt16LE(eocdOffset + 6) === 0, `${arch} archive is split across disks.`);
  const entriesOnDisk = archive.readUInt16LE(eocdOffset + 8);
  const entryCount = archive.readUInt16LE(eocdOffset + 10);
  assert(entriesOnDisk === entryCount, `${arch} archive has an inconsistent entry count.`);
  assert(entryCount === 1, `${arch} archive must contain exactly one entry, found ${entryCount}.`);

  const centralSize = archive.readUInt32LE(eocdOffset + 12);
  const centralOffset = archive.readUInt32LE(eocdOffset + 16);
  assert(
    centralOffset + centralSize <= eocdOffset,
    `${arch} archive central directory extends beyond its declared boundary.`,
  );
  assert(
    archive.readUInt32LE(centralOffset) === ZIP_CENTRAL_DIRECTORY_SIGNATURE,
    `${arch} archive has an invalid central-directory record.`,
  );

  const versionMadeBy = archive.readUInt16LE(centralOffset + 4);
  assert(versionMadeBy >>> 8 === 3, `${arch} archive entry was not created with Unix attributes.`);
  const flags = archive.readUInt16LE(centralOffset + 8);
  assert((flags & 1) === 0, `${arch} bootstrap archive must not be encrypted.`);
  const compressionMethod = archive.readUInt16LE(centralOffset + 10);
  const expectedCrc = archive.readUInt32LE(centralOffset + 16);
  const compressedSize = archive.readUInt32LE(centralOffset + 20);
  const uncompressedSize = archive.readUInt32LE(centralOffset + 24);
  const fileNameLength = archive.readUInt16LE(centralOffset + 28);
  const extraLength = archive.readUInt16LE(centralOffset + 30);
  const commentLength = archive.readUInt16LE(centralOffset + 32);
  const externalAttributes = archive.readUInt32LE(centralOffset + 38);
  const localHeaderOffset = archive.readUInt32LE(centralOffset + 42);
  const entryName = archive
    .subarray(centralOffset + 46, centralOffset + 46 + fileNameLength)
    .toString("utf8");

  assert(
    entryName === "bootstrap",
    `${arch} archive entry must be named bootstrap, got ${entryName}.`,
  );
  assert(extraLength === 0, `${arch} archive central entry contains unexpected extra data.`);
  assert(commentLength === 0, `${arch} archive central entry contains an unexpected comment.`);

  const unixMode = externalAttributes >>> 16;
  assert((unixMode & 0o170000) === 0o100000, `${arch} bootstrap is not a regular file.`);
  assert((unixMode & 0o100) !== 0, `${arch} bootstrap is not owner-executable.`);
  assert(
    archive.readUInt32LE(localHeaderOffset) === ZIP_LOCAL_FILE_HEADER_SIGNATURE,
    `${arch} archive has an invalid local-file header.`,
  );

  const localFlags = archive.readUInt16LE(localHeaderOffset + 6);
  const localCompressionMethod = archive.readUInt16LE(localHeaderOffset + 8);
  const localNameLength = archive.readUInt16LE(localHeaderOffset + 26);
  const localExtraLength = archive.readUInt16LE(localHeaderOffset + 28);
  const localEntryName = archive
    .subarray(localHeaderOffset + 30, localHeaderOffset + 30 + localNameLength)
    .toString("utf8");
  assert(localFlags === flags, `${arch} archive has inconsistent ZIP flags.`);
  assert(
    localCompressionMethod === compressionMethod,
    `${arch} archive has inconsistent compression methods.`,
  );
  assert(localEntryName === entryName, `${arch} archive has inconsistent entry names.`);
  const dataOffset = localHeaderOffset + 30 + localNameLength + localExtraLength;
  const compressed = archive.subarray(dataOffset, dataOffset + compressedSize);
  let bootstrap;
  if (compressionMethod === 0) {
    bootstrap = compressed;
  } else if (compressionMethod === 8) {
    bootstrap = inflateRawSync(compressed);
  } else {
    throw new Error(`${arch} bootstrap uses unsupported ZIP compression ${compressionMethod}.`);
  }

  assert(
    bootstrap.length === uncompressedSize,
    `${arch} bootstrap size mismatch: expected ${uncompressedSize}, got ${bootstrap.length}.`,
  );
  assert(crc32(bootstrap) === expectedCrc, `${arch} bootstrap failed its ZIP CRC check.`);
  assert(
    bootstrap.length >= 20 &&
      bootstrap.subarray(0, 4).equals(Buffer.from([0x7f, 0x45, 0x4c, 0x46])),
    `${arch} bootstrap is not an ELF binary.`,
  );
  assert(bootstrap[4] === 2, `${arch} bootstrap is not a 64-bit ELF binary.`);
  assert(bootstrap[5] === 1, `${arch} bootstrap is not little-endian.`);
  assert(
    bootstrap.readUInt16LE(18) === ELF_MACHINE_BY_ARCH[arch],
    `${arch} bootstrap has ELF machine ${bootstrap.readUInt16LE(18)}; expected ${ELF_MACHINE_BY_ARCH[arch]}.`,
  );

  return bootstrap;
}

export function sha256File(path) {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}

export function verifyBootstrapProvenance(archivePath, provenancePath, arch) {
  assert(existsSync(archivePath), `Missing ${arch} bootstrap archive.`);
  assert(existsSync(provenancePath), `Missing ${arch} bootstrap build provenance.`);

  const bootstrap = readBootstrapEntry(archivePath, arch);
  const provenance = JSON.parse(readFileSync(provenancePath, "utf8"));
  assert(provenance.architecture === arch, `${arch} provenance has the wrong architecture.`);
  assert(
    provenance.binaryName === "shin-bucket-deployment-handler",
    `${arch} provenance has the wrong binary name.`,
  );
  assert(provenance.target === TARGET_BY_ARCH[arch], `${arch} provenance has the wrong target.`);
  assert(
    SHA256_PATTERN.test(provenance.sourceTreeSha256),
    `${arch} provenance has an invalid source-tree digest.`,
  );
  assert(
    SHA256_PATTERN.test(provenance.providerInputSha256),
    `${arch} provenance has an invalid provider-build-input digest.`,
  );
  assert(
    SHA256_PATTERN.test(provenance.buildToolchainSha256),
    `${arch} provenance has an invalid toolchain digest.`,
  );
  assert(
    SHA256_PATTERN.test(provenance.buildEnvironmentSha256),
    `${arch} provenance has an invalid build-environment digest.`,
  );
  assert(
    provenance.bootstrapArchiveSha256 === sha256File(archivePath),
    `${arch} provenance does not match the packaged bootstrap archive.`,
  );
  assert(
    provenance.bootstrapSha256 === createHash("sha256").update(bootstrap).digest("hex"),
    `${arch} provenance does not match the packaged bootstrap binary.`,
  );
}

function verifyTarball(tarball, workDir) {
  const listing = run("tar", ["-tf", tarball], { capture: true })
    .trim()
    .split("\n")
    .filter(Boolean);

  for (const requiredFile of requiredFiles) {
    assert(listing.includes(requiredFile), `Packed tarball is missing ${requiredFile}.`);
  }

  const libraryFiles = listing
    .filter((entry) => entry.startsWith("package/lib/") && !entry.endsWith("/"))
    .sort();
  assert(
    JSON.stringify(libraryFiles) === JSON.stringify(expectedLibraryFiles),
    `Packed library file set differs from the allowlist.\n${libraryFiles.join("\n")}`,
  );

  for (const entry of listing) {
    assert(!entry.endsWith(".map"), `Packed tarball includes source map ${entry}.`);
    for (const prefix of forbiddenTarballPrefixes) {
      assert(!entry.startsWith(prefix), `Packed tarball includes forbidden path ${entry}.`);
    }
  }

  const extractDir = join(workDir, "extract");
  mkdirSync(extractDir, { recursive: true });
  run("tar", ["-xzf", tarball, "-C", extractDir]);
  verifyDeclarations(join(extractDir, "package"));

  for (const arch of ["arm64", "x86_64"]) {
    const bootstrapDir = join(extractDir, "package", "assets", `bootstrap-${arch}`);
    verifyBootstrapProvenance(
      join(bootstrapDir, "bootstrap.zip"),
      join(bootstrapDir, "build-provenance.json"),
      arch,
    );
  }

  const packedPackageJson = JSON.parse(
    readFileSync(join(extractDir, "package", "package.json"), "utf8"),
  );
  assert(
    packedPackageJson.repository.url.includes("github.com/garysassano/shin-bucket-deployment"),
    "Packed package metadata does not point at the current repository.",
  );
  assert(
    packedPackageJson.main === "lib/index.js" && packedPackageJson.types === "lib/index.d.ts",
    "Packed package has unexpected entrypoints.",
  );
  assert(
    JSON.stringify(packedPackageJson.exports) ===
      JSON.stringify({
        ".": { types: "./lib/index.d.ts", default: "./lib/index.js" },
        "./package.json": "./package.json",
      }),
    "Packed package has unexpected exports.",
  );
  assert(packedPackageJson.engines.node === ">=22.0.0", "Packed package has wrong Node engine.");
  assert(
    !("dependencies" in packedPackageJson),
    "Packed package must have zero runtime dependencies; zod and other dev-only packages must not leak.",
  );
  const peerDependencyNames = Object.keys(packedPackageJson.peerDependencies ?? {});
  assert(
    !peerDependencyNames.includes("zod"),
    "zod must not leak into the published package peerDependencies.",
  );
  return packedPackageJson.devDependencies;
}

function verifyStagedProviderArchive(consumerDir, assemblyDir, arch) {
  const manifest = JSON.parse(readFileSync(join(assemblyDir, "ConsumerStack.assets.json"), "utf8"));
  const fileAssets = Object.values(manifest.files ?? {}).filter(
    (asset) => asset.source?.packaging === "file",
  );
  const packagedArchive = join(
    consumerDir,
    "node_modules",
    packageName,
    "assets",
    `bootstrap-${arch}`,
    "bootstrap.zip",
  );
  const packagedDigest = sha256File(packagedArchive);
  const matchingAssets = fileAssets.filter((asset) => {
    const stagedPath = asset.source?.path;
    return (
      typeof stagedPath === "string" &&
      existsSync(join(assemblyDir, stagedPath)) &&
      sha256File(join(assemblyDir, stagedPath)) === packagedDigest
    );
  });
  assert(
    matchingAssets.length === 1,
    `Expected one exact staged ${arch} provider archive, found ${matchingAssets.length}.`,
  );
}

function readZipEntryFromArchive(zipPath, targetName) {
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
    return undefined;
  }
  const cdCount = bytes.readUInt16LE(eocdOffset + 10);
  let cursor = bytes.readUInt32LE(eocdOffset + 16);
  for (let index = 0; index < cdCount; index++) {
    if (bytes.readUInt32LE(cursor) !== 0x02014b50) {
      return undefined;
    }
    const method = bytes.readUInt16LE(cursor + 10);
    const compressedSize = bytes.readUInt32LE(cursor + 20);
    const nameLen = bytes.readUInt16LE(cursor + 28);
    const extraLen = bytes.readUInt16LE(cursor + 30);
    const commentLen = bytes.readUInt16LE(cursor + 32);
    const localHeaderOffset = bytes.readUInt32LE(cursor + 42);
    const name = bytes.subarray(cursor + 46, cursor + 46 + nameLen).toString("utf8");
    cursor += 46 + nameLen + extraLen + commentLen;
    if (name !== targetName) {
      continue;
    }
    const localNameLen = bytes.readUInt16LE(localHeaderOffset + 26);
    const localExtraLen = bytes.readUInt16LE(localHeaderOffset + 28);
    const dataStart = localHeaderOffset + 30 + localNameLen + localExtraLen;
    const raw = bytes.subarray(dataStart, dataStart + compressedSize);
    return method === 0 ? Buffer.from(raw) : inflateRawSync(raw);
  }
  return undefined;
}

function verifyCatalogedConsumerAsset(assemblyDir) {
  const manifest = JSON.parse(readFileSync(join(assemblyDir, "ConsumerStack.assets.json"), "utf8"));
  const catalogAssets = Object.values(manifest.files ?? {}).filter((asset) => {
    const stagedPath = asset.source?.path;
    return (
      asset.source?.packaging === "file" &&
      typeof stagedPath === "string" &&
      stagedPath.endsWith(".zip") &&
      existsSync(join(assemblyDir, stagedPath)) &&
      readZipEntryFromArchive(join(assemblyDir, stagedPath), ".shin/catalog.v1.json") !== undefined
    );
  });
  assert(
    catalogAssets.length === 1,
    `Expected one cataloged ZIP file asset, found ${catalogAssets.length}.`,
  );
  const catalogAsset = catalogAssets[0];
  const stagedArchive = join(assemblyDir, catalogAsset.source.path);
  assert(statSync(stagedArchive).isFile(), "Cataloged asset was not staged as a ZIP file.");
  const catalogBytes = readZipEntryFromArchive(stagedArchive, ".shin/catalog.v1.json");
  assert(catalogBytes, "Cataloged archive did not contain .shin/catalog.v1.json.");
  const catalog = JSON.parse(catalogBytes.toString("utf8"));
  assert(catalog.version === 1, "Cataloged asset did not contain the authenticated v1 schema.");
  assert(
    catalog.entries.length === 1 &&
      catalog.entries[0].path === "index.html" &&
      catalog.entries[0].size === 2 &&
      catalog.entries[0].md5 === "444bcb3a3fcf8389296c49467f27e1d6",
    "Cataloged asset contained unexpected entry metadata.",
  );

  const template = JSON.parse(
    readFileSync(join(assemblyDir, "ConsumerStack.template.json"), "utf8"),
  );
  const deployment = Object.values(template.Resources ?? {}).find(
    (resource) => resource.Type === "AWS::CloudFormation::CustomResource",
  );
  assert(deployment, "Consumer template is missing the Shin custom resource.");
  const sourceCatalogs = deployment.Properties?.SourceCatalogs;
  assert(Array.isArray(sourceCatalogs), "Consumer template is missing SourceCatalogs.");
  assert(
    sourceCatalogs.length === deployment.Properties.SourceBucketNames.length,
    "SourceCatalogs is not aligned with the source arrays.",
  );
  assert(
    sourceCatalogs.length === 1 &&
      sourceCatalogs[0].Version === 1 &&
      sourceCatalogs[0].Sha256 === createHash("sha256").update(catalogBytes).digest("hex"),
    "Consumer template catalog digest does not match the staged catalog bytes.",
  );
}

function verifyConsumerInstall(tarball, workDir, peers) {
  const consumerDir = join(workDir, "consumer");
  mkdirSync(consumerDir, { recursive: true });
  writeFileSync(
    join(consumerDir, "package.json"),
    JSON.stringify({ private: true, type: "commonjs" }, null, 2),
  );
  mkdirSync(join(consumerDir, "site"));
  writeFileSync(join(consumerDir, "site", "index.html"), "ok");

  run("npm", ["install", "--ignore-scripts", "--no-audit", "--no-fund", tarball, ...peers], {
    cwd: consumerDir,
  });

  assert(
    !existsSync(join(consumerDir, "node_modules", "cargo-lambda-cdk")),
    "Consumer install unexpectedly installed cargo-lambda-cdk.",
  );

  writeFileSync(
    join(consumerDir, "tsconfig.json"),
    JSON.stringify(
      {
        compilerOptions: {
          target: "ES2022",
          module: "Node20",
          strict: true,
          skipLibCheck: true,
        },
        include: ["index.ts"],
      },
      null,
      2,
    ),
  );
  writeFileSync(
    join(consumerDir, "index.ts"),
    [
      'import { App, Stack } from "aws-cdk-lib";',
      'import { Bucket } from "aws-cdk-lib/aws-s3";',
      `import { DEFAULT_FAILURE_DIAGNOSTICS, DEFAULT_MAX_COMPRESSION_RATIO, DEFAULT_MAX_UNCOMPRESSED_ENTRY_BYTES, DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB, DEFAULT_TRANSFER_MAX_CONCURRENCY, DestinationWriteRetryJitter, FailureDiagnostics, ProviderSharing, ShinBucketDeployment, type ShinBucketDeploymentAdvancedTransferTuning, type ShinBucketDeploymentDestination, type ShinBucketDeploymentBundlingCommandHooks, type ShinBucketDeploymentBundlingDockerOptions, type ShinBucketDeploymentBundlingOptions, type ShinBucketDeploymentLocalBuildOptions, type ShinBucketDeploymentProps, type ShinBucketDeploymentProviderLambdaOptions, type ShinBucketDeploymentSourceProcessingOptions, type ShinBucketDeploymentTransferOptions, Source, ValidationError } from "${packageName}";`,
      "",
      "const app = new App();",
      'const stack = new Stack(app, "ConsumerStack");',
      'const bucket = new Bucket(stack, "Bucket");',
      "const destination: ShinBucketDeploymentDestination = { bucket };",
      "const sourceProcessing: ShinBucketDeploymentSourceProcessingOptions = { extract: true, maxUncompressedEntryBytes: DEFAULT_MAX_UNCOMPRESSED_ENTRY_BYTES, maxCompressionRatio: DEFAULT_MAX_COMPRESSION_RATIO };",
      "const hooks: ShinBucketDeploymentBundlingCommandHooks = { beforeBundling: () => [], afterBundling: () => [] };",
      "const docker: ShinBucketDeploymentBundlingDockerOptions = { network: 'host' };",
      "const bundling: ShinBucketDeploymentBundlingOptions = { commandHooks: hooks, dockerOptions: docker };",
      "const buildOptions: ShinBucketDeploymentLocalBuildOptions = { projectPath: 'rust', bundling };",
      "void buildOptions;",
      "const localBuild: ShinBucketDeploymentLocalBuildOptions | undefined = undefined;",
      "const providerLambda: ShinBucketDeploymentProviderLambdaOptions = {",
      "  sharing: ProviderSharing.DEPLOYMENT,",
      "  failureDiagnostics: FailureDiagnostics.STANDARD,",
      "  ...(localBuild === undefined ? {} : { localBuild }),",
      "};",
      "const advancedTuning: ShinBucketDeploymentAdvancedTransferTuning = {",
      "  destinationWriteRetry: { jitter: DestinationWriteRetryJitter.FULL },",
      "};",
      "const transfer: ShinBucketDeploymentTransferOptions = { advancedTuning };",
      'if (DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB !== 2048) throw new Error("invalid provider memory default export");',
      'if (DEFAULT_TRANSFER_MAX_CONCURRENCY !== 64) throw new Error("invalid transfer default export");',
      'if (DEFAULT_MAX_UNCOMPRESSED_ENTRY_BYTES !== 1073741824) throw new Error("invalid entry-size default export");',
      'if (DEFAULT_MAX_COMPRESSION_RATIO !== 100) throw new Error("invalid compression-ratio default export");',
      'if (DEFAULT_FAILURE_DIAGNOSTICS !== FailureDiagnostics.STANDARD) throw new Error("invalid diagnostics default export");',
      "const minimal: ShinBucketDeploymentProps = {",
      '  sources: [Source.asset("site")],',
      "  destination,",
      "};",
      'new ShinBucketDeployment(stack, "Deploy", minimal);',
      "const complete: ShinBucketDeploymentProps = {",
      '  sources: [Source.data("complete.txt", "complete")],',
      '  destination: { bucket, keyPrefix: "complete" },',
      "  sourceProcessing,",
      "  providerLambda,",
      "  transfer,",
      "};",
      'new ShinBucketDeployment(stack, "CompleteDeploy", complete);',
      "app.synth();",
      'const validationError: ValidationError = new ValidationError("ConsumerValidation", "expected", stack);',
      'if (validationError.code !== "ConsumerValidation") throw new Error("ValidationError export is invalid");',
      "",
    ].join("\n"),
  );
  // Use the verifier's runtime for declarations and both consumers, even if PATH
  // also contains a contributor Node installation. process.execPath predates Node 22.0.0.
  run(process.execPath, [join(consumerDir, "node_modules/typescript/bin/tsc"), "--noEmit"], {
    cwd: consumerDir,
  });

  const synthLines = [
    'const assert = require("node:assert/strict");',
    'const { App, Stack } = require("aws-cdk-lib");',
    'const { Template } = require("aws-cdk-lib/assertions");',
    'const { Bucket } = require("aws-cdk-lib/aws-s3");',
    'const { Architecture } = require("aws-cdk-lib/aws-lambda");',
    `const { DEFAULT_FAILURE_DIAGNOSTICS, DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB, DEFAULT_TRANSFER_MAX_CONCURRENCY, DestinationWriteRetryJitter, FailureDiagnostics, ProviderSharing, ShinBucketDeployment, Source, ValidationError } = require("${packageName}");`,
    "",
    "assert.equal(DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB, 2048);",
    "assert.equal(DEFAULT_TRANSFER_MAX_CONCURRENCY, 64);",
    "assert.equal(DEFAULT_FAILURE_DIAGNOSTICS, FailureDiagnostics.STANDARD);",
    `const app = new App({ outdir: ${JSON.stringify(join(workDir, "cdk.out-cjs"))} });`,
    'const stack = new Stack(app, "ConsumerStack");',
    'const bucket = new Bucket(stack, "Bucket");',
    'new ShinBucketDeployment(stack, "Deploy", {',
    '  sources: [Source.asset("site")],',
    '  destination: { bucket, keyPrefix: "shared" },',
    "});",
    'new ShinBucketDeployment(stack, "IsolatedDeploy", {',
    '  sources: [Source.data("index.txt", "isolated")],',
    '  destination: { bucket, keyPrefix: "isolated" },',
    "  providerLambda: {",
    "    architecture: Architecture.X86_64,",
    "    sharing: ProviderSharing.DEPLOYMENT,",
    "    failureDiagnostics: FailureDiagnostics.STANDARD,",
    "  },",
    "  transfer: {",
    "    advancedTuning: { destinationWriteRetry: { jitter: DestinationWriteRetryJitter.FULL } },",
    "  },",
    "});",
    'assert.equal(Object.keys(Template.fromStack(stack).findResources("AWS::Lambda::Function")).length, 2);',
    'Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", { Architectures: ["arm64"] });',
    'Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", { Architectures: ["x86_64"] });',
    "app.synth();",
    'const validationStack = new Stack(app, "ValidationStack");',
    'const validationBucket = new Bucket(validationStack, "Bucket");',
    "let validationError;",
    "try {",
    '  new ShinBucketDeployment(validationStack, "Deploy", {',
    '    sources: [Source.data("index.txt", "ok")],',
    "    destination: { bucket: validationBucket },",
    '    cloudfrontInvalidation: { paths: ["/*"] },',
    "  });",
    "} catch (error) {",
    "  validationError = error;",
    "}",
    "assert.ok(validationError instanceof ValidationError);",
    'assert.equal(validationError.name, "ValidationError");',
    'assert.equal(validationError.code, "ShinBucketDeploymentCloudFrontDistributionRequired");',
    'assert.equal(validationError.constructPath, "ValidationStack/Deploy");',
    "",
  ];
  writeFileSync(join(consumerDir, "synth.cjs"), synthLines.join("\n"));
  run(process.execPath, ["synth.cjs"], { cwd: consumerDir });
  for (const arch of ["arm64", "x86_64"]) {
    verifyStagedProviderArchive(consumerDir, join(workDir, "cdk.out-cjs"), arch);
  }
  verifyCatalogedConsumerAsset(join(workDir, "cdk.out-cjs"));

  writeFileSync(
    join(consumerDir, "synth.mjs"),
    [
      'import assert from "node:assert/strict";',
      'import { App, Stack } from "aws-cdk-lib";',
      'import { Template } from "aws-cdk-lib/assertions";',
      'import { Bucket } from "aws-cdk-lib/aws-s3";',
      'import { Architecture } from "aws-cdk-lib/aws-lambda";',
      `import { DEFAULT_FAILURE_DIAGNOSTICS, DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB, DEFAULT_TRANSFER_MAX_CONCURRENCY, DestinationWriteRetryJitter, FailureDiagnostics, ProviderSharing, ShinBucketDeployment, Source, ValidationError } from "${packageName}";`,
      "",
      "assert.equal(DEFAULT_PROVIDER_LAMBDA_MEMORY_SIZE_MIB, 2048);",
      "assert.equal(DEFAULT_TRANSFER_MAX_CONCURRENCY, 64);",
      "assert.equal(DEFAULT_FAILURE_DIAGNOSTICS, FailureDiagnostics.STANDARD);",
      `const app = new App({ outdir: ${JSON.stringify(join(workDir, "cdk.out-esm"))} });`,
      'const stack = new Stack(app, "ConsumerStack");',
      'const bucket = new Bucket(stack, "Bucket");',
      'new ShinBucketDeployment(stack, "Deploy", {',
      '  sources: [Source.asset("site")],',
      '  destination: { bucket, keyPrefix: "shared" },',
      "});",
      'new ShinBucketDeployment(stack, "IsolatedDeploy", {',
      '  sources: [Source.data("index.txt", "isolated")],',
      '  destination: { bucket, keyPrefix: "isolated" },',
      "  providerLambda: {",
      "    architecture: Architecture.X86_64,",
      "    sharing: ProviderSharing.DEPLOYMENT,",
      "    failureDiagnostics: FailureDiagnostics.STANDARD,",
      "  },",
      "  transfer: {",
      "    advancedTuning: { destinationWriteRetry: { jitter: DestinationWriteRetryJitter.FULL } },",
      "  },",
      "});",
      'assert.equal(Object.keys(Template.fromStack(stack).findResources("AWS::Lambda::Function")).length, 2);',
      'Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", { Architectures: ["arm64"] });',
      'Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", { Architectures: ["x86_64"] });',
      "app.synth();",
      'const validationStack = new Stack(app, "ValidationStack");',
      'const validationBucket = new Bucket(validationStack, "Bucket");',
      "let validationError;",
      "try {",
      '  new ShinBucketDeployment(validationStack, "Deploy", {',
      '    sources: [Source.data("index.txt", "ok")],',
      "    destination: { bucket: validationBucket },",
      '    cloudfrontInvalidation: { paths: ["/*"] },',
      "  });",
      "} catch (error) {",
      "  validationError = error;",
      "}",
      "assert.ok(validationError instanceof ValidationError);",
      'assert.equal(validationError.name, "ValidationError");',
      'assert.equal(validationError.code, "ShinBucketDeploymentCloudFrontDistributionRequired");',
      'assert.equal(validationError.constructPath, "ValidationStack/Deploy");',
      "",
    ].join("\n"),
  );
  run(process.execPath, ["synth.mjs"], { cwd: consumerDir });
  for (const arch of ["arm64", "x86_64"]) {
    verifyStagedProviderArchive(consumerDir, join(workDir, "cdk.out-esm"), arch);
  }
  verifyCatalogedConsumerAsset(join(workDir, "cdk.out-esm"));

  writeFileSync(
    join(consumerDir, "build-modes.cjs"),
    [
      'const assert = require("node:assert/strict");',
      'const { mkdirSync, renameSync, writeFileSync } = require("node:fs");',
      'const { dirname, join } = require("node:path");',
      'const Module = require("node:module");',
      'const { App, Stack } = require("aws-cdk-lib");',
      'const { Template } = require("aws-cdk-lib/assertions");',
      'const { Architecture } = require("aws-cdk-lib/aws-lambda");',
      'const { Bucket } = require("aws-cdk-lib/aws-s3");',
      "const originalLoad = Module._load;",
      "let compilerLoads = 0;",
      "Module._load = function(request, ...args) {",
      '  if (request === "cargo-lambda-cdk") compilerLoads++;',
      "  return originalLoad.call(this, request, ...args);",
      "};",
      `const { ProviderSharing, ShinBucketDeployment, Source, ValidationError } = require("${packageName}");`,
      `const packageRoot = dirname(dirname(require.resolve("${packageName}")));`,
      `const assemblyRoot = ${JSON.stringify(join(workDir, "cdk.out-build-modes"))};`,
      "function create(id, providerLambda) {",
      "  const app = new App({ outdir: join(assemblyRoot, id) });",
      '  const stack = new Stack(app, id, { stackName: id.replaceAll("_", "-") });',
      '  const bucket = new Bucket(stack, "Bucket");',
      '  const deployment = new ShinBucketDeployment(stack, "Deploy", {',
      '    sources: [Source.data("index.txt", "ok")], destination: { bucket }, providerLambda,',
      "  });",
      "  return { stack, deployment };",
      "}",
      "for (const architecture of [Architecture.ARM_64, Architecture.X86_64]) {",
      '  const { stack } = create("Prebuilt-" + architecture.name, { architecture });',
      '  Template.fromStack(stack).hasResourceProperties("AWS::Lambda::Function", { Architectures: [architecture.name] });',
      "}",
      'assert.equal(compilerLoads, 0, "prebuilt imports and synthesis must not load the compiler peer");',
      'const projectPath = join(__dirname, "provider");',
      "mkdirSync(projectPath);",
      'writeFileSync(join(projectPath, "Cargo.toml"), "[package]\\nname = \\"provider\\"\\nversion = \\"0.0.0\\"\\n");',
      'assert.throws(() => create("ExplicitLocal", { localBuild: { projectPath } }), error => error instanceof ValidationError && error.code === "ShinBucketDeploymentCargoLambdaMissing" && error.message.includes("cargo-lambda-cdk"));',
      'assert.equal(compilerLoads, 1, "only explicit localBuild loads the compiler peer");',
      'assert.throws(() => create("InvalidSharing", { sharing: ProviderSharing.STACK, localBuild: { projectPath } }), error => error instanceof ValidationError && error.code === "ShinBucketDeploymentLocalProviderBuildSharing");',
      'assert.equal(compilerLoads, 1, "invalid sharing must fail before loading the compiler peer");',
      "for (const architecture of [Architecture.ARM_64, Architecture.X86_64]) {",
      '  const archive = join(packageRoot, "assets", "bootstrap-" + architecture.name, "bootstrap.zip");',
      '  const id = "Prebuilt-" + architecture.name;',
      '  const handler = () => Object.keys(Template.fromStack(create(id, { architecture }).stack).findResources("AWS::Lambda::Function"))[0];',
      "  const original = handler();",
      '  renameSync(archive, archive + ".hidden");',
      "  try {",
      '    assert.throws(() => create("Missing-" + architecture.name, { architecture }), error => error instanceof ValidationError && error.code === "ShinBucketDeploymentPrebuiltProviderArchiveMissing" && error.message.includes("bootstrap-" + architecture.name + "/bootstrap.zip") && error.message.includes("pnpm build:bootstrap") && error.message.includes("providerLambda.localBuild"));',
      '    assert.equal(compilerLoads, 1, "a missing prebuilt archive must not load the compiler peer");',
      '    writeFileSync(archive, "different bootstrap");',
      '    assert.notEqual(handler(), original, "a new app must see the rebuilt provider archive");',
      '  } finally { renameSync(archive + ".hidden", archive); }',
      "}",
      "Module._load = originalLoad;",
      "",
    ].join("\n"),
  );
  run(process.execPath, ["build-modes.cjs"], { cwd: consumerDir });

  writeFileSync(
    join(consumerDir, "provider-subnets.cjs"),
    [
      'const assert = require("node:assert/strict");',
      'const { App, CfnParameter, Fn, Stack, Token } = require("aws-cdk-lib");',
      'const { Template } = require("aws-cdk-lib/assertions");',
      'const { Subnet, SubnetType, Vpc } = require("aws-cdk-lib/aws-ec2");',
      'const { Bucket } = require("aws-cdk-lib/aws-s3");',
      `const { ShinBucketDeployment, Source } = require("${packageName}");`,
      `const app = new App({ outdir: ${JSON.stringify(join(workDir, "cdk.out-provider-subnets"))} });`,
      'const stack = new Stack(app, "SubnetStack");',
      'new CfnParameter(stack, "SubnetId", { type: "AWS::EC2::Subnet::Id" });',
      'const vpc = new Vpc(stack, "Vpc", {',
      '  availabilityZones: ["eu-central-1a", "eu-central-1b"], natGateways: 0,',
      '  subnetConfiguration: [{ name: "App", subnetType: SubnetType.PRIVATE_ISOLATED }],',
      "});",
      "function deploy(id, providerLambda) {",
      "  return new ShinBucketDeployment(stack, id, {",
      '    sources: [Source.data("index.txt", "subnets")],',
      '    destination: { bucket: new Bucket(stack, id + "Bucket") }, providerLambda,',
      "  });",
      "}",
      "let filterCalls = 0;",
      "const filter = (index) => ({ selectSubnets: (subnets) => { filterCalls++; return subnets.slice(index, index + 1); } });",
      'const first = deploy("First", { vpc, vpcSubnets: { subnetFilters: [filter(0)] } });',
      'const second = deploy("Second", { vpc, vpcSubnets: { subnetFilters: [filter(1)] } });',
      'const equivalent = deploy("Equivalent", { vpc, vpcSubnets: { subnets: vpc.isolatedSubnets.slice(0, 1) } });',
      "assert.notEqual(first.handlerFunction, second.handlerFunction);",
      "assert.equal(first.handlerFunction, equivalent.handlerFunction);",
      "assert.equal(filterCalls, 2);",
      'const importedVpc = Vpc.fromVpcAttributes(stack, "ImportedVpc", {',
      '  vpcId: "vpc-0123456789abcdef0", availabilityZones: ["eu-central-1a"],',
      '  isolatedSubnetIds: [Fn.ref("SubnetId")], isolatedSubnetRouteTableIds: ["rtb-imported"],',
      "});",
      'const sameSubnet = Subnet.fromSubnetAttributes(stack, "SameSubnet", {',
      '  subnetId: Token.asString({ resolve: () => ({ Ref: "SubnetId" }) }),',
      '  availabilityZone: "eu-central-1a", routeTableId: "rtb-imported",',
      "});",
      'const imported = deploy("Imported", { vpc: importedVpc });',
      'const same = deploy("Same", { vpc: importedVpc, vpcSubnets: { subnets: [sameSubnet] } });',
      "assert.equal(imported.handlerFunction, same.handlerFunction);",
      'const handlers = Template.fromStack(stack).findResources("AWS::Lambda::Function");',
      'for (const [deployment, expected] of [[first, stack.resolve([vpc.isolatedSubnets[0].subnetId])], [second, stack.resolve([vpc.isolatedSubnets[1].subnetId])], [imported, [{ Ref: "SubnetId" }]]]) {',
      "  assert.deepEqual(handlers[stack.getLogicalId(deployment.handlerFunction.node.defaultChild)].Properties.VpcConfig.SubnetIds, expected);",
      "}",
      "app.synth();",
      'const publicStack = new Stack(new App(), "PublicSubnetStack");',
      'const publicVpc = new Vpc(publicStack, "Vpc", { maxAzs: 2, natGateways: 0 });',
      "const publicSubnet = publicVpc.publicSubnets[0];",
      'const importedPublic = Subnet.fromSubnetAttributes(publicStack, "ImportedPublic", {',
      "  subnetId: Token.asString({ resolve: () => publicStack.resolve(publicSubnet.subnetId) }),",
      "  availabilityZone: publicSubnet.availabilityZone, routeTableId: publicSubnet.routeTable.routeTableId,",
      "});",
      "function publicDeploy(id, subnet) {",
      "  return new ShinBucketDeployment(publicStack, id, {",
      '    sources: [Source.data("index.txt", "public subnet")],',
      '    destination: { bucket: new Bucket(publicStack, id + "Bucket") },',
      "    providerLambda: { vpc: publicVpc, vpcSubnets: { subnets: [subnet] } },",
      "  });",
      "}",
      'publicDeploy("Imported", importedPublic);',
      'assert.throws(() => publicDeploy("ActualPublic", publicSubnet), error => error.code === "ShinBucketDeploymentProviderPublicSubnet");',
      "",
    ].join("\n"),
  );
  run(process.execPath, ["provider-subnets.cjs"], { cwd: consumerDir });
}

function main() {
  const options = parseOptions(process.argv.slice(2));
  const workDir = mkdtempSync(join(tmpdir(), "shin-package-"));
  try {
    if (!options.tarball) {
      for (const arch of ["arm64", "x86_64"]) {
        const bootstrapDir = join(repoRoot, "assets", `bootstrap-${arch}`);
        verifyBootstrapProvenance(
          join(bootstrapDir, "bootstrap.zip"),
          join(bootstrapDir, "build-provenance.json"),
          arch,
        );
      }
    }
    // A prepared tarball needs no contributor dependencies or local bootstrap assets.
    const tarball = options.tarball ?? packTarball(workDir, options.packDestination);
    console.log(
      `Verifying ${packageName} on Node ${process.version}; tarball SHA-256: ${sha256File(tarball)}`,
    );
    const dev = verifyTarball(tarball, workDir);
    const floor = ["aws-cdk-lib@2.276.0", "constructs@10.6.0", "typescript@6.0.3"];
    const pinned = ["aws-cdk-lib", "constructs", "typescript"].map((name) => {
      const version = dev?.[name];
      assert(/^\d+\.\d+\.\d+$/.test(version), `Missing exact development version for ${name}`);
      return `${name}@${version}`;
    });
    for (const [label, peers] of [
      ["floor", floor],
      ["pinned", pinned],
    ]) {
      console.log(`Checking ${label} consumer with ${peers.join(", ")}`);
      verifyConsumerInstall(tarball, join(workDir, label), peers);
    }
    console.log(`Verified ${packageName} package smoke test.`);
    if (options.packDestination) {
      console.log(`TARBALL=${tarball}`);
    }
  } finally {
    rmSync(workDir, { recursive: true, force: true });
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  main();
}
