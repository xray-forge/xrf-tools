import * as fs from "node:fs";
import * as path from "node:path";

import { findStaleIncrementalDirectories, readIncrementalDirectories } from "./incremental.mjs";
import { findStaleUnits } from "./stale.mjs";
import { readUnits } from "./units.mjs";

/**
 * Finds and removes a profile's stale directories: its stale units' and their incremental ones. Both hold for as long
 * as no build of the profile runs, so call them under its build lock.
 */

/**
 * @typedef {object} IStaleDirectory
 * @property {string} directory - a directory to remove
 * @property {string} crate - the package or crate it belongs to
 * @property {number} size - the bytes removing it frees
 */

/**
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @param {import("./stale.mjs").ILockedPackages} locked - the packages builds take now
 * @param {number} usedSince - when a directory must have been used last to stay, in milliseconds
 * @returns {{ stale: Array<IStaleDirectory>, total: number }} what to remove from it, out of how many directories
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
 * Removes directories, passing over one a running program holds open. A unit's fingerprint goes last, so the next prune
 * finds a unit this one could not finish.
 *
 * @param {ReadonlyArray<IStaleDirectory>} stale - directories to remove
 * @returns {Array<IStaleDirectory>} those removed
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
 * @returns {number} the bytes removing it frees: a file linked from elsewhere too, as an executable is, frees none
 */
function measure(directory) {
  return fs
    .readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => fs.statSync(path.join(entry.parentPath, entry.name)))
    .reduce((total, file) => total + (file.nlink > 1 ? 0 : file.size), 0);
}
