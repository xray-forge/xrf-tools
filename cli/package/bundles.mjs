import * as fs from "node:fs";
import * as path from "node:path";

import { REPOSITORY_ROOT } from "./licenses.mjs";

/**
 * Native libraries and licences that the desktop application's Tauri configurations bundle.
 *
 * Every package reads these maps, so each library is listed once, with its destination and licences.
 */
const EDITOR = path.join(REPOSITORY_ROOT, "bin", "xrf-editor");

/**
 * @typedef {object} BundledFile
 * @property {string} source - File in the checkout.
 * @property {string} target - Path in the packed install.
 */

/**
 * @param {ReadonlyArray<string>} configurations - Names of the application's Tauri configurations.
 * @returns {Array<BundledFile>} Every file they bundle.
 */
export function listBundledFiles(configurations) {
  return configurations.flatMap((file) => {
    /**
     * @type {Record<string, string>}
     */
    const map = JSON.parse(fs.readFileSync(path.join(EDITOR, file), "utf8")).bundle?.resources ?? {};

    return Object.entries(map).map(([source, target]) => ({
      source: path.resolve(EDITOR, source),
      target: path.normalize(target),
    }));
  });
}

/**
 * Copies bundled files to their paths in an install.
 *
 * @param {string} install - Top level of the install being packed.
 * @param {ReadonlyArray<BundledFile>} files - Files to copy.
 */
export function copyBundledFiles(install, files) {
  for (const file of files) {
    fs.cpSync(file.source, path.join(install, file.target), { recursive: true });
  }
}
