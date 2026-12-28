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
import { copyBundledFiles, listBundledFiles } from "./bundles.mjs";
import { REPOSITORY_ROOT, writeBinaryLicenses } from "./licenses.mjs";

/**
 * Packs a built native game into its release archive, laid out as a game install's top level.
 *
 * It holds:
 *
 * - the game and the MCP bridge that drives it;
 * - `bin/` with the native libraries the desktop application ships (the shader compiler, NVIDIA's DLSS runtimes and
 *   Steam Audio) and SDL's;
 * - `gamedata/shaders/xrf/` with the renderer's shader sources to override;
 * - `licenses/` with each library's licence and the notices of everything compiled into the executables.
 *
 * It ships no other game data: the game plays the install it is extracted into.
 *
 * The symbols are packed apart, as only a developer reading a crash needs them. That archive repeats the executables,
 * since tools find a `.pdb` through its own.
 *
 * Usage: node cli/package/game.mjs [--profile release] --name xrf-game-windows-x64
 *
 * Writes `target/package/<name>.zip` and `target/package/<name>-symbols.zip`.
 */
const EXECUTABLES = ["xrf-game.exe", "xrf-game-mcp.exe"];
// Function names and line tables of the executables. Cargo names a `.pdb` after the crate, with underscores.
const SYMBOLS = ["xrf_game.pdb", "xrf_game_mcp.pdb"];
const SDL = path.join(REPOSITORY_ROOT, ".sdks", "sdl3");
// Configurations of the application's Windows build with DLSS, which ships the libraries the game shares.
const BUNDLE_MAPS = ["tauri.conf.json", "tauri.windows.conf.json", "tauri.dlss.conf.json"];
// Libraries the game loads from its install (`RendererLibraries`, `AudioAcoustics`, `PlatformLibrary`). The packed
// install is checked for them, so a change of the application's maps cannot drop one unnoticed.
const LOADED_LIBRARIES = ["SDL3.dll", "dxcompiler.dll", "nvngx_dlss.dll", "nvngx_dlssd.dll", "phonon.dll"];

if (process.platform !== "win32") {
  throw new Error("The native game is packaged on Windows only");
}

const { profile, name } = parsePackageArguments();
const built = path.join(REPOSITORY_ROOT, "target", profile);
const bundled = listBundledFiles(BUNDLE_MAPS);

for (const required of [
  ...[...EXECUTABLES, ...SYMBOLS].map((it) => path.join(built, it)),
  ...bundled.map((it) => it.source),
]) {
  if (!fs.existsSync(required)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, required)}' is missing: build the game first`);
  }
}

// Default features, DLSS among them, as `cargo make build-game-release` builds the game.
const graph = { binary: "xrf-game" };

packArchive(name, (install) => {
  const binaries = path.join(install, BINARIES_DIRECTORY);
  const licenses = path.join(install, LICENSES_DIRECTORY);

  for (const executable of EXECUTABLES) {
    fs.copyFileSync(path.join(built, executable), path.join(install, executable));
  }

  fs.mkdirSync(binaries, { recursive: true });
  fs.mkdirSync(licenses, { recursive: true });
  fs.copyFileSync(path.join(SDL, "SDL3.dll"), path.join(binaries, "SDL3.dll"));
  fs.copyFileSync(path.join(SDL, "LICENSE.txt"), path.join(licenses, "SDL3-LICENSE.txt"));

  copyBundledFiles(install, bundled);

  const missing = LOADED_LIBRARIES.filter((file) => !fs.existsSync(path.join(binaries, file)));

  if (missing.length > 0) {
    throw new Error(`The application's bundle maps no longer place what the game loads in bin/: ${missing.join(", ")}`);
  }

  requireNoLfsPointers(binaries);
  copyShaderSources(install);
  writeBinaryLicenses(licenses, graph);
});

packArchive(`${name}-symbols`, (symbols) => {
  for (const file of [...EXECUTABLES, ...SYMBOLS]) {
    fs.copyFileSync(path.join(built, file), path.join(symbols, file));
  }
});
