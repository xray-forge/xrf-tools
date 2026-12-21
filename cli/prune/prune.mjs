import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { parseArgs } from "node:util";

import { BUILD_LOCK, runUnderBuildLock } from "./lock.mjs";
import { findStaleDirectories, removeDirectories } from "./profile.mjs";
import { parseLockfile } from "./stale.mjs";

/**
 * Removes what earlier builds left in Cargo's build directory and no build takes any more, which Cargo itself never
 * does: units replaced by a later copy, built from a dependency `Cargo.lock` has dropped, or neither built nor built
 * against for `--days`, and their incremental directories. Removing one a build does take costs that crate's rebuild
 * and nothing else. A profile being built is left alone, by a dry run too, as what it holds changes underneath.
 */
const REPOSITORY_ROOT = path.resolve(import.meta.dirname, "..", "..");
const DAY = 24 * 60 * 60 * 1000;
/** How many crates a dry run lists for each profile, the largest first. */
const LISTED_CRATES = 15;

/**
 * @typedef {import("./profile.mjs").IStaleDirectory} IStaleDirectory
 */

/**
 * @typedef {object} IPruneArguments
 * @property {boolean} isDryRun - whether to list what a prune would remove in place of removing it
 * @property {number} days - after how many days unused output goes
 */

/**
 * @returns {IPruneArguments} what the script was asked for: `[--dry-run] [--days <n>]`
 */
function parsePruneArguments() {
  const { values } = parseArgs({
    options: {
      "dry-run": { type: "boolean", default: false },
      days: { type: "string", default: "3" },
    },
  });
  const days = Number(values.days);

  if (!(days > 0)) {
    throw new Error(`--days takes a number of days above zero, not '${values.days}'`);
  }

  return { isDryRun: values["dry-run"], days };
}

/**
 * @returns {string} the directory Cargo builds in, as its configuration sets it
 */
function readBuildDirectory() {
  const metadata = cp.execFileSync(
    "cargo",
    ["metadata", "--no-deps", "--locked", "--offline", "--format-version", "1"],
    { cwd: REPOSITORY_ROOT, encoding: "utf8", maxBuffer: Infinity, stdio: ["ignore", "pipe", "inherit"] }
  );

  return JSON.parse(metadata).build_directory;
}

/**
 * @param {ReadonlyArray<IStaleDirectory>} stale - directories to remove
 * @returns {number} the bytes removing them frees
 */
function sumSizes(stale) {
  return stale.reduce((total, { size }) => total + size, 0);
}

/**
 * @param {number} bytes - a size
 * @returns {string} it in gigabytes
 */
function formatSize(bytes) {
  return `${(bytes / 1024 ** 3).toFixed(2)} GB`;
}

/**
 * Lists what a prune would remove, by crate.
 *
 * @param {ReadonlyArray<IStaleDirectory>} stale - directories to remove
 */
function list(stale) {
  const crates = [...Map.groupBy(stale, ({ crate }) => crate)]
    .map(([crate, directories]) => ({ crate, count: directories.length, size: sumSizes(directories) }))
    .sort((left, right) => right.size - left.size);

  for (const { crate, count, size } of crates.slice(0, LISTED_CRATES)) {
    console.info(`  ${formatSize(size).padStart(9)}  ${crate} (${count})`);
  }

  if (crates.length > LISTED_CRATES) {
    const rest = crates.slice(LISTED_CRATES);

    console.info(`  ${formatSize(sumSizes(rest)).padStart(9)}  ${rest.length} more crates`);
  }
}

const { isDryRun, days } = parsePruneArguments();
const locked = parseLockfile(fs.readFileSync(path.join(REPOSITORY_ROOT, "Cargo.lock"), "utf8"));
const usedSince = Date.now() - days * DAY;
const buildDirectory = readBuildDirectory();
const profiles = fs
  .readdirSync(buildDirectory)
  .filter((name) => ["build", BUILD_LOCK].every((entry) => fs.existsSync(path.join(buildDirectory, name, entry))));
let freed = 0;

for (const profile of profiles) {
  const directory = path.join(buildDirectory, profile);
  const isPruned = await runUnderBuildLock(directory, () => {
    const { stale, total } = findStaleDirectories(directory, locked, usedSince);
    const pruned = isDryRun ? stale : removeDirectories(stale);
    const size = sumSizes(pruned);

    freed += size;
    console.info(
      `${profile}: ${formatSize(size)} ${isDryRun ? "to free" : "freed"}, ${pruned.length} of ${total} directories`
    );

    if (isDryRun) {
      list(stale);
    }
  });

  if (!isPruned) {
    console.warn(`${profile}: a build is running, so it is left alone`);
  }
}

console.info(`${formatSize(freed)} ${isDryRun ? "would be freed" : "freed"} in ${buildDirectory}`);
