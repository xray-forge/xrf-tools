import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import {
  BINARIES_DIRECTORY,
  copyShaderSources,
  LICENSES_DIRECTORY,
  packArchive,
  parsePackageArguments,
  requireNoLfsPointers,
} from "./archive.mjs";
import { renderNpmLicenses, REPOSITORY_ROOT, writeBinaryLicenses, writeText } from "./licenses.mjs";

/**
 * Packs a built desktop application into the archive it ships as, laid out as a game install's top level: the
 * executable, `bin/` with the native libraries Tauri copied beside it (the shader compiler, Steam Audio and, in DLSS
 * builds, NVIDIA's runtimes), `gamedata/shaders/xrf/` with the renderer's shader sources to override, and `licenses/`
 * with each library's licence and the notices of everything compiled into the executable: the repository's own, the Rust crates, the npm packages of the embedded page, and the credits
 * workspace crates keep for code they adapt.
 *
 * Usage: node cli/package/editor.mjs [--profile release] --name xrf-editor-windows-x64
 * Writes `target/package/<name>.zip`.
 */
const EXECUTABLE = "xrf-editor.exe";

if (process.platform !== "win32") {
  throw new Error("The desktop application is packaged on Windows only");
}

const { profile, name } = parsePackageArguments();
const built = path.join(REPOSITORY_ROOT, "target", profile);
const executable = path.join(built, EXECUTABLE);
const binaries = path.join(built, BINARIES_DIRECTORY);
const libraryLicenses = path.join(built, LICENSES_DIRECTORY);

for (const required of [executable, binaries, libraryLicenses]) {
  if (!fs.existsSync(required)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, required)}' is missing: build the application first`);
  }
}

requireNoLfsPointers(binaries);

const isDlss = fs.existsSync(path.join(binaries, "nvngx_dlss.dll"));
// The page's packages, as the release UI build recorded them beside its bundle.
const npmPackages = path.join(REPOSITORY_ROOT, "packages", "xrf-editor-ui", "target", "licenses", "npm-packages.json");
const graph = { binary: "xrf-editor", features: isDlss ? ["dlss"] : [] };

console.info(`Packing xrf-editor ${isDlss ? "with" : "without"} DLSS`);

packArchive(name, (install) => {
  const licenses = path.join(install, LICENSES_DIRECTORY);

  fs.copyFileSync(executable, path.join(install, EXECUTABLE));
  fs.cpSync(binaries, path.join(install, BINARIES_DIRECTORY), { recursive: true });
  fs.cpSync(libraryLicenses, licenses, { recursive: true });
  copyShaderSources(install);
  writeBinaryLicenses(licenses, graph);
  writeText(path.join(licenses, "xrf-editor-npm-packages.txt"), renderNpmLicenses(npmPackages));
});
