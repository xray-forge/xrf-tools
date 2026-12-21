import * as fs from "node:fs";
import * as path from "node:path";

/**
 * Matches rustc's incremental directories, `incremental/<crate>-<hash>/`, to the units they belong to. Their hash is
 * rustc's own and Cargo records it nowhere, but rustc closes a directory's session while the unit's build runs, so the
 * unit is the one of that crate being built then.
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

/** How far a file's time may lie outside the build that wrote it, in milliseconds. */
const TIME_TOLERANCE = 50;

/**
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @returns {Array<IIncrementalDirectory>} its incremental directories, none where the profile builds without them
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
 * @param {ReadonlyArray<IIncrementalDirectory>} directories - a profile's incremental directories
 * @param {ReadonlyArray<IUnit>} units - its units
 * @param {ReadonlySet<IUnit>} stale - the stale ones among them
 * @param {number} usedSince - when a directory no unit claims must have been written last to stay, in milliseconds
 * @returns {Array<IIncrementalDirectory>} the directories of stale units alone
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
