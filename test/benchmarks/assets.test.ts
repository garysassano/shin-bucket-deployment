import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { deflateRawSync, gzipSync } from "node:zlib";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import {
  ASSET_GENERATOR_VERSION,
  ensureBenchmarkAssets,
  renderBenchmarkBinary,
} from "../../benchmarks/src/assets";

describe("benchmark assets", () => {
  let outputRoot: string;

  beforeAll(() => {
    outputRoot = mkdtempSync(join(tmpdir(), "shin-benchmark-assets-"));
  });

  afterAll(() => {
    rmSync(outputRoot, { force: true, recursive: true });
  });

  it("renders deterministic SHA-256 counter-mode binary data", () => {
    const first = renderBenchmarkBinary(1024 * 1024, 0x12345678);
    const second = renderBenchmarkBinary(first.length, 0x12345678);
    const differentSeed = renderBenchmarkBinary(first.length, 0x12345679);

    expect(second).toEqual(first);
    expect(differentSeed).not.toEqual(first);
  });

  it("produces binary data that does not materially compress", () => {
    const data = renderBenchmarkBinary(1024 * 1024, 0xabcdef01);
    const compressed = gzipSync(data, { level: 9 });

    expect(compressed.length / data.length).toBeGreaterThan(0.99);
  });

  it("regenerates assets when the generator marker version is stale", () => {
    const bundle = ensureBenchmarkAssets({
      assetProfile: "tiny-many",
      state: "baseline",
      outputRoot,
    });
    const markerPath = `${bundle.root}.generated.json`;
    const filePath = join(bundle.root, "robots.txt");
    const expectedContents = readFileSync(filePath);
    const marker = JSON.parse(readFileSync(markerPath, "utf8")) as Record<string, unknown>;

    writeFileSync(filePath, "stale fixture");
    writeFileSync(markerPath, `${JSON.stringify({ ...marker, generatorVersion: 1 })}\n`);

    ensureBenchmarkAssets({ assetProfile: "tiny-many", state: "baseline", outputRoot });

    expect(readFileSync(filePath)).toEqual(expectedContents);
    expect(JSON.parse(readFileSync(markerPath, "utf8"))).toMatchObject({
      generatorVersion: ASSET_GENERATOR_VERSION,
      profile: "tiny-many",
      state: "baseline",
    });
  });

  it("generates fixtures the provider's archive-expansion guard accepts", () => {
    // The provider rejects any entry over DEFAULT_MAX_COMPRESSION_RATIO (100:1). Filling a
    // file by repeating one block reached 140:1-220:1, which failed every deploy and also
    // measured an archive hundreds of times smaller than the bytes written. Assert real
    // per-entry ratios so neither regression can return silently.
    const bundle = ensureBenchmarkAssets({
      assetProfile: "tiny-many",
      state: "baseline",
      outputRoot,
    });

    const ratios = readdirSync(bundle.root, { recursive: true, withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => readFileSync(join(entry.parentPath, entry.name)))
      .filter((contents) => contents.length >= 4096)
      .map((contents) => contents.length / deflateRawSync(contents).length);

    expect(ratios.length).toBeGreaterThan(0);
    expect(Math.max(...ratios)).toBeLessThan(100);
  });

  it("regenerates assets whose contents no longer match the marker digest", () => {
    const bundle = ensureBenchmarkAssets({
      assetProfile: "tiny-many",
      state: "baseline",
      outputRoot,
    });
    const filePath = join(bundle.root, "robots.txt");
    const expectedContents = readFileSync(filePath);

    const corrupted = Buffer.alloc(expectedContents.length, 0x78);
    writeFileSync(filePath, corrupted);
    const markerPath = `${bundle.root}.generated.json`;
    const marker = JSON.parse(readFileSync(markerPath, "utf8")) as {
      files: Array<{ path: string; sha256: string }>;
    };
    const entry = marker.files.find((file) => file.path === "robots.txt");
    if (!entry) throw new Error("missing robots.txt marker");
    entry.sha256 = createHash("sha256").update(corrupted).digest("hex");
    writeFileSync(markerPath, JSON.stringify(marker));
    ensureBenchmarkAssets({ assetProfile: "tiny-many", state: "baseline", outputRoot });

    expect(readFileSync(filePath)).toEqual(expectedContents);
  });

  it("keeps every retained prune-state file byte-identical to baseline", () => {
    const baseline = ensureBenchmarkAssets({
      assetProfile: "tiny-many",
      state: "baseline",
      outputRoot,
    });
    const pruned = ensureBenchmarkAssets({
      assetProfile: "tiny-many",
      state: "pruned",
      outputRoot,
    });
    const retainedFiles = listFiles(pruned.root);

    expect(retainedFiles.length).toBeGreaterThan(0);
    expect(retainedFiles.length).toBeLessThan(baseline.fileCount);
    for (const path of retainedFiles) {
      expect(fileDigest(join(pruned.root, path)), path).toBe(fileDigest(join(baseline.root, path)));
    }
  });

  it("keeps generator metadata outside the deployed source and accounts for data sources", () => {
    const baseline = ensureBenchmarkAssets({
      assetProfile: "marker-heavy",
      state: "baseline",
      outputRoot,
    });
    const changed = ensureBenchmarkAssets({
      assetProfile: "marker-heavy",
      state: "changed",
      outputRoot,
    });

    expect(listFiles(baseline.root)).not.toContain(".generated.json");
    expect(baseline.fileCount).toBe(listFiles(baseline.root).length + 1);
    expect(baseline.totalBytes).toBe(
      listFiles(baseline.root).reduce(
        (sum, path) => sum + statSync(join(baseline.root, path)).size,
        0,
      ) +
        16 * 1024 * 1024,
    );
    expect(baseline.sourceCount).toBe(2);
    expect(changed.assetManifestSha256).not.toBe(baseline.assetManifestSha256);
  });

  it("generates the uncataloged profile with the mixed file shape", () => {
    const mixed = ensureBenchmarkAssets({ assetProfile: "mixed", state: "baseline", outputRoot });
    const uncataloged = ensureBenchmarkAssets({
      assetProfile: "uncataloged",
      state: "baseline",
      outputRoot,
    });

    expect(listFiles(uncataloged.root).sort()).toEqual(listFiles(mixed.root).sort());
    expect(uncataloged.fileCount).toBe(mixed.fileCount);
    expect(uncataloged.totalBytes).toBe(mixed.totalBytes);
    expect(uncataloged.sourceRoots).toEqual([uncataloged.root]);
  });

  it("generates the multipart-large profile above the 32 MiB multipart threshold with selective updates", () => {
    const baseline = ensureBenchmarkAssets({
      assetProfile: "multipart-large",
      state: "baseline",
      outputRoot,
    });
    const changed = ensureBenchmarkAssets({
      assetProfile: "multipart-large",
      state: "changed",
      outputRoot,
    });

    const bundles = listFiles(baseline.root)
      .filter((path) => path.startsWith("assets/bundles/"))
      .sort();
    expect(bundles).toHaveLength(2);
    for (const path of bundles) {
      expect(statSync(join(baseline.root, path)).size, path).toBeGreaterThanOrEqual(
        32 * 1024 * 1024,
      );
    }
    const [unchangedBundle, changedBundle] = bundles;
    if (!unchangedBundle || !changedBundle) {
      throw new Error("expected two multipart-large bundle files");
    }
    expect(fileDigest(join(changed.root, unchangedBundle))).toBe(
      fileDigest(join(baseline.root, unchangedBundle)),
    );
    expect(fileDigest(join(changed.root, changedBundle))).not.toBe(
      fileDigest(join(baseline.root, changedBundle)),
    );
  });

  it("splits the copy-archives profile into four independently changing sources", () => {
    const baseline = ensureBenchmarkAssets({
      assetProfile: "copy-archives",
      state: "baseline",
      outputRoot,
    });
    const changed = ensureBenchmarkAssets({
      assetProfile: "copy-archives",
      state: "changed",
      outputRoot,
    });

    expect(baseline.sourceRoots).toHaveLength(4);
    expect(baseline.sourceCount).toBe(4);
    // Every archive must change, so no phase silently degenerates into a no-op copy.
    for (const root of baseline.sourceRoots) {
      expect(listFiles(root).length).toBeGreaterThan(0);
      const relativeRoot = relative(baseline.root, root);
      const changedRoot = join(changed.root, relativeRoot);
      expect(
        listFiles(root).some(
          (path) => fileDigest(join(root, path)) !== fileDigest(join(changedRoot, path)),
        ),
        relativeRoot,
      ).toBe(true);
    }
  });

  it("keeps the committed snapshot inventory equal to tracked Markdown references", () => {
    const repositoryRoot = join(__dirname, "..", "..");
    const snapshotDirectory = join(repositoryRoot, "benchmarks", "snapshots");
    const snapshots = existsSync(snapshotDirectory)
      ? readdirSync(snapshotDirectory)
          .filter((path) => path.endsWith(".svg"))
          .sort()
      : [];
    const trackedMarkdown = execFileSync("git", ["ls-files", "--", "*.md"], {
      cwd: repositoryRoot,
      encoding: "utf8",
    })
      .trim()
      .split("\n")
      .filter(
        (path) => path && !path.startsWith("archive/") && existsSync(join(repositoryRoot, path)),
      );
    const markdownReferences = trackedMarkdown.flatMap((path) =>
      [...readFileSync(join(repositoryRoot, path), "utf8").matchAll(/snapshots\/([^\s)>]+\.svg)/g)]
        .map((match) => match[1])
        .filter((path): path is string => path !== undefined),
    );

    expect([...new Set(markdownReferences)].sort()).toEqual(snapshots);
  });

  it("classifies unsupported README snapshot concurrency as historical", () => {
    const repositoryRoot = join(__dirname, "..", "..");
    const readme = readFileSync(join(repositoryRoot, "benchmarks", "README.md"), "utf8");
    const validationSource = readFileSync(join(repositoryRoot, "src", "validation.ts"), "utf8");
    const currentMaximum = Number(
      validationSource.match(/const MAX_CONCURRENCY = (?<maximum>\d+);/)?.groups?.maximum,
    );
    const sections = readme
      .split(/^## /m)
      .slice(1)
      .map((section) => {
        const newline = section.indexOf("\n");
        return {
          heading: section.slice(0, newline),
          body: section.slice(newline + 1),
        };
      });

    expect(currentMaximum).toBeGreaterThan(0);

    for (const section of sections) {
      const { heading, body } = section;
      const concurrency = Number(
        heading.match(/\/ (?<concurrency>\d+) Snapshot$/)?.groups?.concurrency,
      );
      if (!Number.isFinite(concurrency) || concurrency <= currentMaximum) continue;

      expect(heading).toContain("Historical");
      expect(body).toMatch(/cannot be synthesized by\s+the current construct/i);
    }
  });
});

function listFiles(root: string, directory = root): string[] {
  return readdirSync(directory).flatMap((entry) => {
    const path = join(directory, entry);
    return statSync(path).isDirectory() ? listFiles(root, path) : [relative(root, path)];
  });
}

function fileDigest(path: string): string {
  return createHash("sha256").update(readFileSync(path)).digest("hex");
}
