import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import { packArchive, parsePackageArguments } from "./archive.mjs";
import { findCrateNotices, renderCrateLicenses, renderCrateNotices, REPOSITORY_ROOT, writeText } from "./licenses.mjs";

/**
 * Packs a built CLI into the archive it ships as: one `xrf-cli/` folder with the executable, the repository licence and
 * `licenses.txt`, the notices of every crate compiled into it.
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

const graph = { binary: "xrf-cli" };

packArchive(name, "xrf-cli", (folder) => {
  fs.copyFileSync(executable, path.join(folder, EXECUTABLE));
  fs.copyFileSync(path.join(REPOSITORY_ROOT, "LICENSE"), path.join(folder, "LICENSE"));
  writeText(
    path.join(folder, "licenses.txt"),
    [renderCrateLicenses(graph), renderCrateNotices(findCrateNotices(graph))].filter(Boolean).join("\n")
  );
});
