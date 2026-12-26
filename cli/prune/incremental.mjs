import * as fs from "node:fs";
import * as path from "node:path";

/**
 * Matches rustc's incremental directories, `incremental/<crate>-<hash>/`, to the units they belong to.
 *
 * The hash is rustc's own, and Cargo does not record it. Rustc closes a directory's session while the unit builds, so
 * the directory belongs to the unit of that crate being built then.
 */

/**
 * @typedef {import("./units.mjs").IUnit} IUnit
 */

/**
 * @typedef {object} IIncrementalDirectory
 * @property {string} directory - the directory
 * @property {string} crate - the crate's name
 * @property {number} writtenAt - when its last session was closed, in milliseconds
 */

/**
 * Tolerance for a file's time outside the build that wrote it, in milliseconds.
 */
const TIME_TOLERANCE = 50;

/**
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @returns {Array<IIncrementalDirectory>} its incremental directories, empty when the profile builds without them
 */
export function readIncrementalDirectories(profileDirectory) {
  const incremental = path.join(profileDirectory, "incremental");

  if (!fs.existsSync(incremental)) {
    return [];
  }

  return fs.readdirSync(incremental).map((name) => {
    const directory = path.join(incremental, name);
    const sessions = fs.readdirSync(directory, { withFileTypes: true }).filter((entry) => entry.isDirectory());

    return {
      directory,
      crate: name.slice(0, name.lastIndexOf("-")),
      writtenAt: Math.max(0, ...sessions.map((entry) => fs.statSync(path.join(directory, entry.name)).mtimeMs)),
    };
  });
}

/**
 * Finds the incremental directories that belong to stale units alone, and old ones that no unit claims.
 *
 * @param {ReadonlyArray<IIncrementalDirectory>} directories - a profile's incremental directories
 * @param {ReadonlyArray<IUnit>} units - the profile's units
 * @param {ReadonlySet<IUnit>} stale - the stale units among them
 * @param {number} usedSince - earliest write time that keeps a directory no unit claims, in milliseconds
 * @returns {Array<IIncrementalDirectory>} the stale directories
 */
export function findStaleIncrementalDirectories(directories, units, stale, usedSince) {
  const byCrate = Map.groupBy(units, (unit) => unit.crate);

  return directories.filter(({ crate, writtenAt }) => {
    const owners = (byCrate.get(crate) ?? []).filter(
      (unit) => writtenAt >= unit.startedAt - TIME_TOLERANCE && writtenAt <= unit.builtAt + TIME_TOLERANCE
    );

    return owners.length > 0 ? owners.every((unit) => stale.has(unit)) : writtenAt < usedSince;
  });
}
