import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { releaseNotes } from "./release-notes.mjs";

export function prepareRelease(pkg, notes, version) {
  assert(/^(?:0|[1-9]\d*)(?:\.(?:0|[1-9]\d*)){2}$/.test(version), "Expected X.Y.Z");
  const current = JSON.parse(pkg).version;
  const previous = current.split(".");
  const change = version
    .split(".")
    .map((n, i) => BigInt(n) - BigInt(previous[i]))
    .find(Boolean);
  assert(change > 0n, "Version must increase");
  const marker = /^## Unreleased\r?$/gm;
  assert.equal(notes.match(marker)?.length, 1, "Expected one Unreleased heading");
  const promoted = notes.replace(marker, `## Unreleased\n\n## ${version}`);
  releaseNotes(promoted, version);
  const updated = pkg.replace(`"version": "${current}"`, `"version": "${version}"`);
  assert.equal(JSON.parse(updated).version, version);
  return { pkg: updated, notes: promoted };
}

if (process.argv[1] && fileURLToPath(import.meta.url) === resolve(process.argv[1])) {
  const notesFile = "docs/breaking-changes.md";
  const [version, ...extra] = process.argv.slice(2).filter((arg) => arg !== "--");
  assert(version && !extra.length, "Usage: pnpm release:prepare X.Y.Z");
  const next = prepareRelease(
    readFileSync("package.json", "utf8"),
    readFileSync(notesFile, "utf8"),
    version,
  );
  writeFileSync(notesFile, next.notes);
  writeFileSync("package.json", next.pkg);
}
