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
import { REPOSITORY_ROOT, writeBinaryLicenses } from "./licenses.mjs";

/**
 * Packs a built native game into the archive it ships as, laid out as a game install's top level: the game and the MCP
 * bridge that drives it, `bin/` with the native libraries the desktop application ships (the shader compiler, NVIDIA's
 * DLSS runtimes and Steam Audio) and SDL's, `gamedata/shaders/xrf/` with the renderer's shader sources to override, and
 * `licenses/` with each library's licence and the notices of everything compiled into the executables. Other game data
 * is not included: the game plays the install it is extracted into.
 *
 * Usage: node cli/package/game.mjs [--profile release] --name xrf-game-windows-x64
 * Writes `target/package/<name>.zip`.
 */
const EXECUTABLES = ["xrf-game.exe", "xrf-game-mcp.exe"];
const SDL = path.join(REPOSITORY_ROOT, ".sdks", "sdl3");
const EDITOR = path.join(REPOSITORY_ROOT, "bin", "xrf-editor");
// The application's bundled files on Windows with DLSS: the game ships the libraries the application does.
const BUNDLE_MAPS = ["tauri.conf.json", "tauri.windows.conf.json", "tauri.dlss.conf.json"];
// What the game loads from its install (`RendererLibraries`, `AudioAcoustics`, `PlatformLibrary`), checked in the packed
// install so a map moved for the application cannot ship a game that falls back to the checkout.
const LOADED_LIBRARIES = ["SDL3.dll", "dxcompiler.dll", "nvngx_dlss.dll", "nvngx_dlssd.dll", "phonon.dll"];

if (process.platform !== "win32") {
  throw new Error("The native game is packaged on Windows only");
}

const { profile, name } = parsePackageArguments();
const built = path.join(REPOSITORY_ROOT, "target", profile);
const bundled = readBundleMaps();

for (const required of [...EXECUTABLES.map((it) => path.join(built, it)), ...bundled.map((it) => it.source)]) {
  if (!fs.existsSync(required)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, required)}' is missing: build the game first`);
  }
}

// The game's default features, as `cargo make build-game-release` builds it, DLSS among them.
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

  for (const file of bundled) {
    fs.cpSync(file.source, path.join(install, file.target), { recursive: true });
  }

  const missing = LOADED_LIBRARIES.filter((file) => !fs.existsSync(path.join(binaries, file)));

  if (missing.length > 0) {
    throw new Error(`The application's bundle maps no longer place what the game loads in bin/: ${missing.join(", ")}`);
  }

  requireNoLfsPointers(binaries);
  copyShaderSources(install);
  writeBinaryLicenses(licenses, graph);
});

/**
 * @typedef {object} BundledFile
 * @property {string} source - The file in the checkout.
 * @property {string} target - Its path in the packed install.
 */

/**
 * @returns {Array<BundledFile>} Every file the desktop application's Tauri configurations bundle on Windows with DLSS,
 *   as source and packed path.
 */
function readBundleMaps() {
  return BUNDLE_MAPS.flatMap((file) => {
    /** @type {Record<string, string>} */
    const map = JSON.parse(fs.readFileSync(path.join(EDITOR, file), "utf8")).bundle?.resources ?? {};

    return Object.entries(map).map(([source, target]) => ({
      source: path.resolve(EDITOR, source),
      target: path.normalize(target),
    }));
  });
}
