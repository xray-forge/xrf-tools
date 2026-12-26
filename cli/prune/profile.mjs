import * as fs from "node:fs";
import * as path from "node:path";

import { findStaleIncrementalDirectories, readIncrementalDirectories } from "./incremental.mjs";
import { findStaleUnits } from "./stale.mjs";
import { readUnits } from "./units.mjs";

/**
 * Finds and removes a profile's stale directories: those of its stale units and the incremental ones.
 *
 * Call both functions under the profile's build lock, since a build changes what they read.
 */

/**
 * @typedef {object} IStaleDirectory
 * @property {string} directory - the directory to remove
 * @property {string} crate - the package or crate it belongs to
 * @property {number} size - bytes freed by removing it
 */

/**
 * Finds the directories of a profile that no build uses any more.
 *
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @param {import("./stale.mjs").ILockedPackages} locked - the packages `Cargo.lock` holds
 * @param {number} usedSince - earliest use time that keeps a directory, in milliseconds
 * @returns {{ stale: Array<IStaleDirectory>, total: number }} the stale directories, and the number of all directories
 */
export function findStaleDirectories(profileDirectory, locked, usedSince) {
  const units = readUnits(profileDirectory);

  if (units.length === 0 && fs.readdirSync(path.join(profileDirectory, "build")).length > 0) {
    throw new Error(`No unit is read in '${profileDirectory}': this Cargo lays its build directory out another way`);
  }

  const incremental = readIncrementalDirectories(profileDirectory);
  const staleUnits = findStaleUnits(units, locked, usedSince);
  const stale = [
    ...[...staleUnits].map((unit) => ({ directory: unit.directory, crate: unit.package })),
    ...findStaleIncrementalDirectories(incremental, units, staleUnits, usedSince).map(({ directory, crate }) => ({
      directory,
      crate: crate.replaceAll("_", "-"),
    })),
  ];

  return {
    stale: stale.map((it) => ({ ...it, size: measure(it.directory) })),
    total: units.length + incremental.length,
  };
}

/**
 * Removes directories, skipping one that a running program holds open.
 *
 * A unit's fingerprint goes last, so the next prune finds a unit this one could not finish.
 *
 * @param {ReadonlyArray<IStaleDirectory>} stale - directories to remove
 * @returns {Array<IStaleDirectory>} the directories removed
 */
export function removeDirectories(stale) {
  return stale.filter(({ directory, crate }) => {
    try {
      fs.rmSync(path.join(directory, "out"), { recursive: true, force: true });
      fs.rmSync(directory, { recursive: true, force: true });

      return true;
    } catch (error) {
      console.warn(`  ${crate} is not removed whole, so the next prune takes the rest: ${error.message}`);

      return false;
    }
  });
}

/**
 * @param {string} directory - a directory
 * @returns {number} bytes freed by removing it; a file with another hard link, as an executable has, frees none
 */
function measure(directory) {
  return fs
    .readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => fs.statSync(path.join(entry.parentPath, entry.name)))
    .reduce((total, file) => total + (file.nlink > 1 ? 0 : file.size), 0);
}
