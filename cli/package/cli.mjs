import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import { LICENSES_DIRECTORY, packArchive, parsePackageArguments } from "./archive.mjs";
import { REPOSITORY_ROOT, writeBinaryLicenses } from "./licenses.mjs";

/**
 * Packs a built CLI into the archive it ships as, laid out as a game install's top level: the executable and
 * `licenses/` with the repository's licence and the notices of every crate compiled into it.
 *
 * Usage: node cli/package/cli.mjs [--profile release] --name xrf-cli-windows-x64
 * Writes `target/package/<name>.zip` on Windows and `target/package/<name>.tar.gz` on Linux.
 */
const EXECUTABLE = process.platform === "win32" ? "xrf-cli.exe" : "xrf-cli";

if (process.platform !== "win32" && process.platform !== "linux") {
  throw new Error(`The CLI is packaged on Windows and Linux only, not '${process.platform}'`);
}

const { profile, name } = parsePackageArguments();
const executable = path.join(REPOSITORY_ROOT, "target", profile, EXECUTABLE);

if (!fs.existsSync(executable)) {
  throw new Error(`'${path.relative(REPOSITORY_ROOT, executable)}' is missing: build the CLI first`);
}

packArchive(name, (install) => {
  fs.copyFileSync(executable, path.join(install, EXECUTABLE));
  writeBinaryLicenses(path.join(install, LICENSES_DIRECTORY), { binary: "xrf-cli" });
});
