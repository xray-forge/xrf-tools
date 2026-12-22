import * as fs from "node:fs";
import * as path from "node:path";

import { REPOSITORY_ROOT } from "./licenses.mjs";

/**
 * The native libraries and licences the desktop application's Tauri configurations bundle, which every package ships
 * from the same maps, so a library is listed once with where it goes and the licences that go with it.
 */
const EDITOR = path.join(REPOSITORY_ROOT, "bin", "xrf-editor");

/**
 * @typedef {object} BundledFile
 * @property {string} source - The file in the checkout.
 * @property {string} target - Its path in the packed install.
 */

/**
 * @param {ReadonlyArray<string>} configurations - Names of the application's Tauri configurations.
 * @returns {Array<BundledFile>} Every file they bundle, as source and packed path.
 */
export function listBundledFiles(configurations) {
  return configurations.flatMap((file) => {
    /** @type {Record<string, string>} */
    const map = JSON.parse(fs.readFileSync(path.join(EDITOR, file), "utf8")).bundle?.resources ?? {};

    return Object.entries(map).map(([source, target]) => ({
      source: path.resolve(EDITOR, source),
      target: path.normalize(target),
    }));
  });
}

/**
 * Copies bundled files to where an install holds them.
 *
 * @param {string} install - The install's top level being packed.
 * @param {ReadonlyArray<BundledFile>} files - The files to copy.
 */
export function copyBundledFiles(install, files) {
  for (const file of files) {
    fs.cpSync(file.source, path.join(install, file.target), { recursive: true });
  }
}
