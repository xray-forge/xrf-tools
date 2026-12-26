import * as fs from "node:fs";
import * as path from "node:path";

/**
 * Reads the units of a Cargo build directory.
 *
 * Each `build/<package>/<hash>/` holds the output of one compiler call or build script run, with Cargo's fingerprint of
 * its inputs. The directory's hash covers the unit's features, profile and dependencies, so a change of any makes a new
 * directory and leaves the old one.
 */

/**
 * Path of an unpacked registry crate: `registry/src/<index>/<name>-<version>/`.
 */
const REGISTRY_SOURCE = /[\\/]registry[\\/]src[\\/][^\\/]+[\\/]([^\\/]+)[\\/]/;
/**
 * Path of a checked out Git dependency: `git/checkouts/<repository>-<hash>/<short commit>/`.
 */
const GIT_SOURCE = /[\\/]git[\\/]checkouts[\\/][^\\/]+[\\/]([0-9a-f]+)[\\/]/;
/**
 * First dependency in a dep-info file, with its spaces escaped.
 */
const FIRST_DEPENDENCY = /: ((?:\\ |[^ \r\n])+)/;
/**
 * Prefix of a fingerprint's name before the target's own, as in `lib-xrf_math` and `build-script-build-script-build`.
 */
const TARGET_KIND = /^(?:(?:run-)?build-script-|(?:doc-|test-)?(?:lib-|bin-|bench-|example-|integration-test-))/;

/**
 * @typedef {object} IUnit
 * @property {string} directory - the unit's directory
 * @property {string} package - the package it belongs to
 * @property {string} target - Cargo's name for what it builds, such as `lib-xrf_math` or `test-lib-xrf_math`
 * @property {string} crate - the crate's name in rustc's form, such as `xrf_math`
 * @property {string} variant - profile, compiler flags and platform, as one text to compare
 * @property {string} features - features it is built with, as Cargo lists them
 * @property {string} hash - hash of its fingerprint, empty when its build failed or is still running
 * @property {string | null} source - `<name>-<version>` for a registry crate, a short commit for a Git one, empty for a
 *   workspace crate, or null when unknown
 * @property {ReadonlyArray<string>} dependencies - fingerprint hashes of the units it was built against
 * @property {number} startedAt - when its build started, in milliseconds
 * @property {number} builtAt - when its build ended, in milliseconds
 */

/**
 * @param {string} profileDirectory - a profile's directory, such as `target/debug`
 * @returns {Array<IUnit>} its units, without those whose fingerprint cannot be read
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
 * @returns {IUnit | null} the unit, or null when it holds no readable fingerprint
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
    // Half-written, or laid out by another Cargo: a unit that cannot be read is never judged stale.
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
 * Converts a hash from a fingerprint's JSON to the form in Cargo's hash files: its bytes in hex, lowest first.
 *
 * @param {bigint | number} hash - the hash as the JSON lists it
 * @returns {string} the hash in hex
 */
export function toFingerprintHash(hash) {
  const bytes = Buffer.alloc(8);

  bytes.writeBigUInt64LE(BigInt(hash));

  return bytes.toString("hex");
}

/**
 * @param {string} output - a unit's output directory
 * @returns {string | null} what the unit is compiled from, as `IUnit.source` describes it
 */
function readSource(output) {
  const depInfo = readDirectory(output).find((file) => file.endsWith(".d"));

  return depInfo === undefined ? null : parseSource(fs.readFileSync(path.join(output, depInfo), "utf8"));
}

/**
 * @param {string} depInfo - a unit's dep-info, whose first dependency is the crate's root
 * @returns {string | null} what the unit is compiled from, as `IUnit.source` describes it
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
 * @returns {Array<string>} names of its entries, empty when it is not a directory
 */
function readDirectory(directory) {
  try {
    return fs.readdirSync(directory);
  } catch {
    return [];
  }
}
