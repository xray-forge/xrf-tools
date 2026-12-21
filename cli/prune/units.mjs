import * as fs from "node:fs";
import * as path from "node:path";

/**
 * Reads the units of a Cargo build directory: `build/<package>/<hash>/`, each holding what one compiler call or build
 * script run wrote, with Cargo's fingerprint of what went into it. Cargo hashes a unit's features, profile and
 * dependencies into its directory's name, so a change of any leaves the old directory beside the new one for good.
 */

/** Where a registry's crate is unpacked: `registry/src/<index>/<name>-<version>/`. */
const REGISTRY_SOURCE = /[\\/]registry[\\/]src[\\/][^\\/]+[\\/]([^\\/]+)[\\/]/;
/** Where a Git dependency is checked out: `git/checkouts/<repository>-<hash>/<short commit>/`. */
const GIT_SOURCE = /[\\/]git[\\/]checkouts[\\/][^\\/]+[\\/]([0-9a-f]+)[\\/]/;
/** A dep-info file's first dependency, its spaces escaped. */
const FIRST_DEPENDENCY = /: ((?:\\ |[^ \r\n])+)/;
/** What a fingerprint's name puts before the target's own: `lib-xrf_math`, `build-script-build-script-build`. */
const TARGET_KIND = /^(?:(?:run-)?build-script-|(?:doc-|test-)?(?:lib-|bin-|bench-|example-|integration-test-))/;

/**
 * @typedef {object} IUnit
 * @property {string} directory - the unit's directory
 * @property {string} package - the package it belongs to
 * @property {string} target - Cargo's name for what it builds, such as `lib-xrf_math` or `test-lib-xrf_math`
 * @property {string} crate - the crate's name as rustc takes it, such as `xrf_math`
 * @property {string} variant - its profile, compiler flags and platform, as one text to compare
 * @property {string} features - the features it is built with, as Cargo lists them
 * @property {string} hash - its fingerprint's hash, empty where its build failed or is under way
 * @property {string | null} source - what it is compiled from: `<name>-<version>` for a registry's crate, a short
 *   commit for a Git one, empty for the workspace's own, or null where nothing tells
 * @property {ReadonlyArray<string>} dependencies - the fingerprint hashes of the very units it was built against
 * @property {number} startedAt - when its build started, in milliseconds
 * @property {number} builtAt - when its build ended, in milliseconds
 */

/**
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @returns {Array<IUnit>} its units; a directory Cargo's fingerprint cannot be read from is left out
 */
export function readUnits(profileDirectory) {
  const build = path.join(profileDirectory, "build");
  const units = [];

  for (const name of fs.readdirSync(build)) {
    for (const hash of readDirectory(path.join(build, name))) {
      const unit = readUnit(name, path.join(build, name, hash));

      if (unit !== null) {
        units.push(unit);
      }
    }
  }

  return units;
}

/**
 * @param {string} name - the package's name
 * @param {string} directory - the unit's directory
 * @returns {IUnit | null} the unit, or null where it holds no readable fingerprint
 */
function readUnit(name, directory) {
  const fingerprints = path.join(directory, "fingerprint");
  const description = readDirectory(fingerprints).find((file) => file.endsWith(".json"));

  if (description === undefined) {
    return null;
  }

  const target = description.slice(0, -".json".length);

  try {
    const fingerprint = parseFingerprint(fs.readFileSync(path.join(fingerprints, description), "utf8"));
    const builtAt = fs.statSync(path.join(fingerprints, target)).mtimeMs;
    const started = path.join(fingerprints, "invoked.timestamp");

    return {
      directory,
      package: name,
      target,
      crate: target.replace(TARGET_KIND, "").replaceAll("-", "_"),
      variant: JSON.stringify([
        String(fingerprint.profile),
        fingerprint.rustflags,
        String(fingerprint.config),
        String(fingerprint.compile_kind),
      ]),
      features: fingerprint.features,
      hash: fs.readFileSync(path.join(fingerprints, target), "utf8").trim(),
      source: readSource(path.join(directory, "out")),
      dependencies: fingerprint.deps.map(([, , , hash]) => toFingerprintHash(hash)),
      startedAt: fs.existsSync(started) ? fs.statSync(started).mtimeMs : builtAt,
      builtAt,
    };
  } catch {
    // Written halfway, or by a Cargo laying it out another way: what cannot be read is never judged stale.
    return null;
  }
}

/**
 * Parses a fingerprint, keeping the 64-bit hashes a JavaScript number would round.
 *
 * @param {string} text - the fingerprint's JSON
 * @returns {object} the fingerprint
 */
function parseFingerprint(text) {
  return JSON.parse(text, (_, value, context) =>
    typeof value === "number" && !Number.isSafeInteger(value) ? BigInt(context.source) : value
  );
}

/**
 * @param {bigint | number} hash - a hash as a fingerprint's JSON lists it
 * @returns {string} the same hash as Cargo writes it into the unit's own hash file: its bytes in hex, lowest first
 */
export function toFingerprintHash(hash) {
  const bytes = Buffer.alloc(8);

  bytes.writeBigUInt64LE(BigInt(hash));

  return bytes.toString("hex");
}

/**
 * @param {string} output - a unit's output directory
 * @returns {string | null} what the unit is compiled from, as `IUnit.source` says it
 */
function readSource(output) {
  const depInfo = readDirectory(output).find((file) => file.endsWith(".d"));

  return depInfo === undefined ? null : parseSource(fs.readFileSync(path.join(output, depInfo), "utf8"));
}

/**
 * @param {string} depInfo - a unit's dep-info, whose first dependency is the crate's root
 * @returns {string | null} what the unit is compiled from, as `IUnit.source` says it
 */
export function parseSource(depInfo) {
  const root = FIRST_DEPENDENCY.exec(depInfo)?.[1];

  if (root === undefined) {
    return null;
  }

  return REGISTRY_SOURCE.exec(root)?.[1] ?? GIT_SOURCE.exec(root)?.[1] ?? "";
}

/**
 * @param {string} directory - a directory
 * @returns {Array<string>} its entries' names, none where it is not a directory
 */
function readDirectory(directory) {
  try {
    return fs.readdirSync(directory);
  } catch {
    return [];
  }
}
