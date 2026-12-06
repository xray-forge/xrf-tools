import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

import { packArchive, parsePackageArguments, requireNoLfsPointers } from "./archive.mjs";
import { findCrateNotices, renderCrateLicenses, REPOSITORY_ROOT, writeText } from "./licenses.mjs";

/**
 * Packs a built native game into the archive it ships as. The archive holds one `xrf-game/` folder with the game, the
 * MCP bridge that drives it, SDL's library beside them, `resources/` laid out as the desktop application's (renderer
 * assets, the shader compiler, NVIDIA's DLSS runtime and Steam Audio, each library with its own licence beside it), the
 * repository licence, and `licenses/` with the notices of everything compiled into the executables. Game data is not
 * included: the game is pointed at an installed tree.
 *
 * Usage: node cli/package/game.mjs [--profile release] --name xrf-game-windows-x64
 * Writes `target/package/<name>.zip`.
 */
const EXECUTABLES = ["xrf-game.exe", "xrf-game-mcp.exe"];
const SDL = path.join(REPOSITORY_ROOT, ".sdks", "sdl3");
const EDITOR = path.join(REPOSITORY_ROOT, "bin", "xrf-editor");
// The application's resource maps on Windows with DLSS: the game finds its resources where the application does.
const RESOURCE_MAPS = ["tauri.conf.json", "tauri.windows.conf.json", "tauri.dlss.conf.json"];
// What the game loads from beside its executable (`GameRenderResources`, `GameSound`, `PlatformLibrary`), checked in
// the packed folder so a resource map moved for the application cannot ship a game that falls back to the checkout.
const LOADED_BESIDE = [
  "SDL3.dll",
  "resources/renderer/dxc/dxcompiler.dll",
  "resources/renderer/dlss/nvngx_dlss.dll",
  "resources/audio/steam-audio/phonon.dll",
];

if (process.platform !== "win32") {
  throw new Error("The native game is packaged on Windows only");
}

const { profile, name } = parsePackageArguments();
const built = path.join(REPOSITORY_ROOT, "target", profile);
const resources = readResourceMaps();

for (const required of [...EXECUTABLES.map((it) => path.join(built, it)), ...resources.map((it) => it.source)]) {
  if (!fs.existsSync(required)) {
    throw new Error(`'${path.relative(REPOSITORY_ROOT, required)}' is missing: build the game first`);
  }
}

// The game's default features, as `cargo make build-game-release` builds it, DLSS among them.
const graph = { binary: "xrf-game" };

packArchive(name, "xrf-game", (folder) => {
  const licenses = path.join(folder, "licenses");

  for (const executable of EXECUTABLES) {
    fs.copyFileSync(path.join(built, executable), path.join(folder, executable));
  }

  fs.copyFileSync(path.join(SDL, "SDL3.dll"), path.join(folder, "SDL3.dll"));
  fs.copyFileSync(path.join(SDL, "LICENSE.txt"), path.join(folder, "SDL3-LICENSE.txt"));

  for (const resource of resources) {
    fs.cpSync(resource.source, path.join(folder, resource.target), { recursive: true });
  }

  const missing = LOADED_BESIDE.filter((file) => !fs.existsSync(path.join(folder, file)));

  if (missing.length > 0) {
    throw new Error(`The application's resource maps no longer place what the game loads: ${missing.join(", ")}`);
  }

  requireNoLfsPointers(path.join(folder, "resources"));
  fs.copyFileSync(path.join(REPOSITORY_ROOT, "LICENSE"), path.join(folder, "LICENSE"));
  writeText(path.join(licenses, "rust-crates.txt"), renderCrateLicenses(graph));

  for (const notice of findCrateNotices(graph)) {
    fs.copyFileSync(notice.file, path.join(licenses, notice.name));
  }
});

/**
 * @typedef {object} PackedResource
 * @property {string} source - The file or folder in the checkout.
 * @property {string} target - Its path in the packed folder.
 */

/**
 * @returns {Array<PackedResource>} Every resource the desktop application's Tauri configurations bundle on Windows with
 *   DLSS, as source and packed path.
 */
function readResourceMaps() {
  return RESOURCE_MAPS.flatMap((file) => {
    /** @type {Record<string, string>} */
    const map = JSON.parse(fs.readFileSync(path.join(EDITOR, file), "utf8")).bundle?.resources ?? {};

    return Object.entries(map).map(([source, target]) => ({
      source: path.resolve(EDITOR, source),
      target: path.normalize(target),
    }));
  });
}
