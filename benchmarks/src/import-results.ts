import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual, parseArgs } from "node:util";
import { readBenchmarkEvidence, runsFileFor } from "./model";
import { previewBenchmarkRuns, previewBenchmarkSamples, writeBenchmarkLedger } from "./persistence";
import { renderBenchmarkSnapshots, writeBenchmarkSnapshotManifest } from "./render/readme-snapshot";
import { updateBenchmarkDocs } from "./render/update-ci-docs";
import { CANONICAL_BENCHMARK_CONFIG, selectValidatedBenchmarkRun } from "./validation";

export function importResults(
  directory: string,
  configFile: string,
  refresh: boolean,
  outputFile = "benchmarks/results.jsonl",
): void {
  const inputFile = join(directory, "results.jsonl");
  const evidence = readBenchmarkEvidence(inputFile);
  const runId = evidence.runs[0]?.runId;
  if (!runId || [...evidence.runs, ...evidence.samples].some((row) => row.runId !== runId)) {
    throw new Error("Expected one complete benchmark run.");
  }
  const records = selectValidatedBenchmarkRun({
    ...evidence,
    inputFile,
    configFile,
    scratchRoot: directory,
    runId,
  });
  if (
    refresh &&
    (configFile !== CANONICAL_BENCHMARK_CONFIG ||
      !["shin", "aws"].every((name) => evidence.runs.some((run) => run.implementation === name)))
  ) {
    throw new Error("Only a paired canonical benchmark can refresh documentation.");
  }
  const runsFile = runsFileFor(outputFile);
  const existing =
    existsSync(outputFile) || existsSync(runsFile)
      ? readBenchmarkEvidence(outputFile)
      : { runs: [], samples: [] };
  const prior = {
    runs: existing.runs.filter((row) => row.runId === runId),
    samples: existing.samples.filter((row) => row.runId === runId),
  };
  if (prior.runs.length || prior.samples.length) {
    if (!isDeepStrictEqual(prior, evidence)) {
      throw new Error(`Evidence for ${runId} already exists with different records.`);
    }
  } else {
    const samples = previewBenchmarkSamples(outputFile, evidence.samples);
    const runs = previewBenchmarkRuns(runsFile, evidence.runs);
    writeBenchmarkLedger(outputFile, samples);
    writeBenchmarkLedger(runsFile, runs);
  }
  if (refresh) {
    const snapshots = [
      ...renderBenchmarkSnapshots(records, { filenamePrefix: "ci-" }),
      ...renderBenchmarkSnapshots(records, { memoryMb: 2048, maxConcurrency: 64 }),
    ];
    updateBenchmarkDocs(records, runId);
    execFileSync(
      "pnpm",
      ["exec", "biome", "format", "--write", "benchmarks/README.md", "docs/benchmark.md"],
      { stdio: "inherit" },
    );
    for (const { fileName, svg } of snapshots)
      writeFileSync(join("benchmarks/snapshots", fileName), svg);
    writeBenchmarkSnapshotManifest("benchmarks/snapshots/manifest.json", snapshots, "replace");
  }
  console.log(`Imported ${records.length} samples from ${runId}.`);
}

function download(run: string, root: string): string {
  const metadata = JSON.parse(
    execFileSync("gh", ["api", `repos/{owner}/{repo}/actions/runs/${run}`], { encoding: "utf8" }),
  );
  if (
    metadata.path !== ".github/workflows/aws-benchmark.yml" ||
    metadata.event !== "workflow_dispatch" ||
    metadata.conclusion !== "success"
  ) {
    throw new Error("Expected a successful manual AWS benchmark workflow.");
  }
  execFileSync(
    "gh",
    [
      "run",
      "download",
      run,
      "--pattern",
      `benchmark-complete-*-${metadata.run_attempt}`,
      "--dir",
      root,
    ],
    { stdio: "inherit" },
  );
  const [artifact, ...others] = readdirSync(root);
  if (!artifact || others.length) throw new Error("Expected one complete benchmark artifact.");
  return join(root, artifact);
}

if (require.main === module) {
  const { values, positionals } = parseArgs({
    args: process.argv.slice(2).filter((arg) => arg !== "--"),
    allowPositionals: true,
    options: {
      config: { type: "string", default: CANONICAL_BENCHMARK_CONFIG },
      refresh: { type: "boolean", default: false },
    },
  });
  const [source] = positionals;
  if (!source || positionals.length !== 1)
    throw new Error(
      "Usage: pnpm benchmark:import <Actions run ID or directory> [--config <file>] [--refresh]",
    );
  const scratch = mkdtempSync(join(tmpdir(), "shin-import-"));
  try {
    importResults(
      /^\d+$/.test(source) ? download(source, scratch) : source,
      values.config,
      values.refresh,
    );
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
