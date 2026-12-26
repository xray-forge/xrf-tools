import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import { BINARIES_DIRECTORY, LICENSES_DIRECTORY, packArchive, parsePackageArguments } from "./archive.mjs";
import { copyBundledFiles, listBundledFiles } from "./bundles.mjs";
import { REPOSITORY_ROOT, writeBinaryLicenses } from "./licenses.mjs";

/**
 * Packs a built CLI into its release archive, laid out as a game install's top level.
 *
 * It holds the executable and `licenses/` with the repository's licence and the notices of every crate compiled in. On
 * Windows it adds `bin/` with the shader compiler that the GPU commands use on D3D12, and that library's licences.
 *
 * Usage: node cli/package/cli.mjs [--profile release] --name xrf-cli-windows-x64
 *
 * Writes `target/package/<name>.zip` on Windows and `target/package/<name>.tar.gz` on Linux.
 */
const EXECUTABLE = process.platform === "win32" ? "xrf-cli.exe" : "xrf-cli";
const DXC = path.join(REPOSITORY_ROOT, ".sdks", "dxc");
// Library the CLI loads from its install (`BundledLibrary`, `RendererLibraries`), checked in the packed install.
const DXC_LIBRARY = path.join(BINARIES_DIRECTORY, "dxcompiler.dll");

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

  if (process.platform === "win32") {
    const bundled = listBundledFiles(["tauri.windows.conf.json"]).filter((file) => path.dirname(file.source) === DXC);

    copyBundledFiles(install, bundled);

    if (!fs.existsSync(path.join(install, DXC_LIBRARY))) {
      throw new Error(`The application's bundle maps no longer place '${DXC_LIBRARY}', which the CLI loads`);
    }
  }

  writeBinaryLicenses(path.join(install, LICENSES_DIRECTORY), { binary: "xrf-cli" });
});
