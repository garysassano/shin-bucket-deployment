import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const ciWorkflow = readFileSync(new URL("../.github/workflows/ci.yml", import.meta.url), "utf8");
const releaseWorkflow = readFileSync(
  new URL("../.github/workflows/release.yml", import.meta.url),
  "utf8",
);
const smokeWorkflow = readFileSync(
  new URL("../.github/workflows/deploy-smoke.yml", import.meta.url),
  "utf8",
);

const waitForCiStep = stepBlock(releaseWorkflow, "Wait for CI on this exact commit");
const publishReleaseStep = stepBlock(releaseWorkflow, "Publish notes and verify the release asset");
const destroyGroupsStep = stepBlock(smokeWorkflow, "Destroy every selected group");

test("release workflow restricts publication to tag pushes and keeps manual dispatch read-only", () => {
  const rehearse = jobBlock(releaseWorkflow, "rehearse");
  assert.match(rehearse, /if: github\.event_name == 'workflow_dispatch'/);
  assert.match(rehearse, /uses: \.\/\.github\/workflows\/ci\.yml/);
  assert.doesNotMatch(rehearse, /permissions:/);

  for (const job of ["preflight", "publish", "github-release"]) {
    const block = jobBlock(releaseWorkflow, job);
    assert.match(block, /if: github\.event_name == 'push' && github\.ref_type == 'tag'/);
  }
  assert.match(releaseWorkflow, /digest-mismatch: error/);
  assert.match(releaseWorkflow, /artifact-ids: \$\{\{ needs\.preflight\.outputs\.artifact \}\}/);
});

test("CI workflow supports rerun overwrites and scopes two-checkout comparisons", () => {
  assert.equal((ciWorkflow.match(/overwrite: true/g) ?? []).length, 2);
  assert.match(ciWorkflow, /retention-days: \$\{\{ github\.event_name == 'push' && 14 \|\| 1 \}\}/);
  assert.match(
    ciWorkflow,
    /if: github\.event_name == 'pull_request' && \(startsWith\(github\.event\.pull_request\.title, 'refactor\('\) \|\| startsWith\(github\.event\.pull_request\.title, 'refactor:'\) \|\| contains\(github\.event\.pull_request\.labels\.\*\.name, 'verify-contract'\)\)/,
  );
});

test("release preflight selects the latest successful main push run and its unexpired artifact", (t) => {
  const sha = "a".repeat(40);
  const { result, outputs } = runWaitForCi(t, {
    sha,
    runs: [
      mainRun({ id: 100, sha, conclusion: "failure" }),
      mainRun({ id: 200, sha, conclusion: "success" }),
      mainRun({ id: 250, sha, event: "pull_request", conclusion: "success" }),
    ],
    artifactsByRun: {
      200: [{ id: 9001, name: "consumer-package", expired: false }],
    },
  });
  assert.equal(result.status, 0, result.stderr);
  assert.equal(outputs, "run=200\nartifact=9001\n");
});

for (const failureCase of [
  {
    name: "wrong commit SHA",
    runs: (sha) => [mainRun({ id: 10, sha: sha.replace(/^a/, "b"), conclusion: "success" })],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: false }] },
  },
  {
    name: "pull_request event instead of push",
    runs: (sha) => [mainRun({ id: 10, sha, event: "pull_request", conclusion: "success" })],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: false }] },
  },
  {
    name: "wrong workflow path",
    runs: (sha) => [
      mainRun({ id: 10, sha, path: ".github/workflows/other.yml", conclusion: "success" }),
    ],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: false }] },
  },
  {
    name: "non-main branch",
    runs: (sha) => [mainRun({ id: 10, sha, head_branch: "release", conclusion: "success" })],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: false }] },
  },
  {
    name: "newer failed run after an older success",
    runs: (sha) => [
      mainRun({ id: 10, sha, conclusion: "success" }),
      mainRun({ id: 11, sha, conclusion: "failure" }),
    ],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: false }] },
  },
  {
    name: "missing consumer-package artifact",
    runs: (sha) => [mainRun({ id: 10, sha, conclusion: "success" })],
    artifactsByRun: { 10: [] },
  },
  {
    name: "expired consumer-package artifact",
    runs: (sha) => [mainRun({ id: 10, sha, conclusion: "success" })],
    artifactsByRun: { 10: [{ id: 1, name: "consumer-package", expired: true }] },
  },
  {
    name: "duplicate unexpired consumer-package artifacts",
    runs: (sha) => [mainRun({ id: 10, sha, conclusion: "success" })],
    artifactsByRun: {
      10: [
        { id: 1, name: "consumer-package", expired: false },
        { id: 2, name: "consumer-package", expired: false },
      ],
    },
  },
]) {
  test(`release preflight rejects ${failureCase.name}`, (t) => {
    const sha = "a".repeat(40);
    const { result, outputs } = runWaitForCi(t, {
      sha,
      runs: failureCase.runs(sha),
      artifactsByRun: failureCase.artifactsByRun,
    });
    assert.notEqual(result.status, 0);
    assert.equal(outputs, "");
  });
}

test("GitHub release step creates a draft, verifies its digest, and publishes it", (t) => {
  const { result, calls } = runPublishRelease(t, { initialState: "missing" });
  assert.equal(result.status, 0, result.stderr);
  assert.ok(
    calls.some((line) => line.startsWith("release create v0.18.0 ") && line.includes("--draft")),
  );
  assert.ok(
    calls.some(
      (line) =>
        line.startsWith("release edit v0.18.0 ") &&
        line.includes("--draft=false") &&
        line.includes("--notes-file "),
    ),
  );
});

test("GitHub release rerun verifies an existing published asset and updates notes without --draft=false", (t) => {
  const { result, calls } = runPublishRelease(t, { initialState: "published" });
  assert.equal(result.status, 0, result.stderr);
  assert.ok(!calls.some((line) => line.startsWith("release create ")));
  const edit = calls.find((line) => line.startsWith("release edit v0.18.0 "));
  assert.ok(edit);
  assert.doesNotMatch(edit, /--draft=false/);
});

test("GitHub release step refuses to publish when the uploaded asset digest does not match", (t) => {
  const { result, calls } = runPublishRelease(t, {
    initialState: "draft",
    assetDigest: `sha256:${"0".repeat(64)}`,
  });
  assert.notEqual(result.status, 0);
  assert.ok(calls.some((line) => line.includes("release view v0.18.0 --json assets,isDraft")));
  assert.ok(!calls.some((line) => line.startsWith("release edit ")));
});

test("GitHub release step fails cleanly when no tarball was downloaded", (t) => {
  const { result, calls } = runPublishRelease(t, { initialState: "missing", createTarball: false });
  assert.notEqual(result.status, 0);
  assert.deepEqual(calls, []);
});

test("deploy smoke defaults to simple and attempts every core destroy even after an earlier failure", (t) => {
  assert.match(smokeWorkflow, /default: simple/);
  assert.match(
    smokeWorkflow,
    /SMOKE_GROUPS: \$\{\{ inputs\.group == 'core' && 'simple,marker-replacement,multipart-archive,replacement-safety' \|\| inputs\.group \}\}/,
  );

  for (const failingGroup of ["", "simple"]) {
    const root = mkdtempSync(join(tmpdir(), "shin-smoke-destroy-"));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const bin = join(root, "bin");
    const log = join(root, "invocations.log");
    mkdirSync(bin);
    writeExecutable(
      join(bin, "node"),
      `#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$*" >> "${log}"
if [[ -n "${failingGroup}" && "$*" == *"verify destroy ${failingGroup}" ]]; then
  exit 1
fi
`,
    );
    const script = extractRunScript(destroyGroupsStep);
    const result = spawnSync("bash", ["-euo", "pipefail", "-c", script], {
      encoding: "utf8",
      env: {
        ...process.env,
        PATH: `${bin}:${process.env.PATH}`,
        SMOKE_GROUPS: "simple,marker-replacement,multipart-archive,replacement-safety",
      },
    });
    const invoked = readFileSync(log, "utf8").trim().split("\n");
    assert.deepEqual(invoked, [
      "dist/scenarios/runner.js verify destroy simple",
      "dist/scenarios/runner.js verify destroy marker-replacement",
      "dist/scenarios/runner.js verify destroy multipart-archive",
      "dist/scenarios/runner.js verify destroy replacement-safety",
    ]);
    if (failingGroup) {
      assert.notEqual(result.status, 0);
    } else {
      assert.equal(result.status, 0, result.stderr);
    }
  }
});

function runWaitForCi(t, { sha, runs, artifactsByRun }) {
  const root = mkdtempSync(join(tmpdir(), "shin-release-preflight-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, "bin");
  const outputFile = join(root, "github-output.txt");
  const runsJson = join(root, "runs.json");
  const artifactsJson = join(root, "artifacts.json");
  mkdirSync(bin);
  writeFileSync(outputFile, "");
  writeFileSync(runsJson, JSON.stringify({ workflow_runs: runs }));
  writeFileSync(artifactsJson, JSON.stringify(artifactsByRun));
  writeExecutable(join(bin, "sleep"), "#!/usr/bin/env bash\nexit 0\n");
  writeExecutable(
    join(bin, "gh"),
    `#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "api" && "$2" == *"/workflows/ci.yml/runs?"* ]]; then
  cat "${runsJson}"
  exit 0
fi
if [[ "$1" == "api" && "$2" =~ /runs/([0-9]+)/artifacts ]]; then
  run_id="\${BASH_REMATCH[1]}"
  jq -c --arg id "$run_id" '{artifacts: (.[$id] // [])}' "${artifactsJson}"
  exit 0
fi
echo "Unexpected gh invocation: $*" >&2
exit 1
`,
  );
  const script = extractRunScript(waitForCiStep);
  const result = spawnSync("bash", ["-euo", "pipefail", "-c", script], {
    encoding: "utf8",
    env: {
      ...process.env,
      PATH: `${bin}:${process.env.PATH}`,
      GITHUB_REPOSITORY: "garysassano/shin-bucket-deployment",
      GITHUB_SHA: sha,
      GITHUB_OUTPUT: outputFile,
      GH_TOKEN: "test-token",
    },
  });
  return { result, outputs: readFileSync(outputFile, "utf8") };
}

function runPublishRelease(t, { initialState, assetDigest, createTarball = true }) {
  const root = mkdtempSync(join(tmpdir(), "shin-release-publish-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, "bin");
  const pkgDir = join(root, "release-package");
  const stateFile = join(root, "state.txt");
  const callsFile = join(root, "calls.log");
  mkdirSync(bin);
  mkdirSync(pkgDir);
  writeFileSync(stateFile, initialState);
  writeFileSync(callsFile, "");

  const tarballName = "shin-bucket-deployment-0.18.0.tgz";
  const tarballBytes = Buffer.from("fake-tarball-bytes");
  const expectedDigest = `sha256:${createHash("sha256").update(tarballBytes).digest("hex")}`;
  if (createTarball) {
    writeFileSync(join(pkgDir, tarballName), tarballBytes);
  }
  const reportedDigest = assetDigest ?? expectedDigest;

  writeExecutable(
    join(bin, "gh"),
    `#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$*" >> "${callsFile}"
if [[ "$1" == "api" && "$*" == *"/releases/generate-notes"* ]]; then
  printf '%s\n' '{"body":"## Changes\\n* Test PR\\n"}'
  exit 0
fi
if [[ "$1" == "release" && "$2" == "view" ]]; then
  state=$(cat "${stateFile}")
  if [[ "$state" == "missing" ]]; then
    exit 1
  fi
  is_draft=false
  if [[ "$state" == "draft" ]]; then
    is_draft=true
  fi
  printf '{"isDraft":%s,"assets":[{"name":"%s","digest":"%s"}]}\\n' "$is_draft" "${tarballName}" "${reportedDigest}"
  exit 0
fi
if [[ "$1" == "release" && "$2" == "create" ]]; then
  printf 'draft' > "${stateFile}"
  exit 0
fi
if [[ "$1" == "release" && "$2" == "edit" ]]; then
  if [[ "$*" == *"--draft=false"* ]]; then
    printf 'published' > "${stateFile}"
  fi
  exit 0
fi
echo "Unexpected gh invocation: $*" >&2
exit 1
`,
  );

  const script = extractRunScript(publishReleaseStep);
  const result = spawnSync("bash", ["-euo", "pipefail", "-c", script], {
    cwd: execFileSync("git", ["rev-parse", "--show-toplevel"], { encoding: "utf8" }).trim(),
    encoding: "utf8",
    env: {
      ...process.env,
      PATH: `${bin}:${process.env.PATH}`,
      RUNNER_TEMP: root,
      GITHUB_REPOSITORY: "garysassano/shin-bucket-deployment",
      GITHUB_REF_NAME: "v0.18.0",
      GH_TOKEN: "test-token",
    },
  });
  const calls = readFileSync(callsFile, "utf8").split("\n").filter(Boolean);
  return { result, calls };
}

function mainRun({
  id,
  sha,
  path = ".github/workflows/ci.yml",
  event = "push",
  head_branch = "main",
  status = "completed",
  conclusion = "success",
}) {
  return { id, path, event, head_branch, head_sha: sha, status, conclusion };
}

function jobBlock(workflow, id) {
  const start = workflow.indexOf(`\n  ${id}:\n`);
  assert.notEqual(start, -1, `workflow job ${id} must exist`);
  const rest = workflow.slice(start + id.length + 5);
  const nextJob = rest.search(/\n {2}[a-z0-9-]+:\n/);
  return nextJob === -1 ? rest : rest.slice(0, nextJob);
}

function stepBlock(workflow, name) {
  const block = workflow.split(`      - name: ${name}\n`)[1]?.split("\n      - ")[0];
  assert.ok(block, `workflow step ${name} must exist`);
  return block;
}

function extractRunScript(block) {
  const parts = block.split("        run: |\n");
  assert.ok(parts[1], "step must contain a multiline run block");
  return parts[1]
    .split("\n")
    .map((line) => line.replace(/^ {10}/, ""))
    .join("\n");
}

function writeExecutable(path, content) {
  writeFileSync(path, content);
  chmodSync(path, 0o755);
}
