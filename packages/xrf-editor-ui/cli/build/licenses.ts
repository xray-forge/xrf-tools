import * as fs from "node:fs";
import * as path from "node:path";

import { type Plugin } from "vite";

/**
 * npm package in the bundle, with its licence files, in the shape `cli/package/licenses.mjs` reads.
 */
interface IBundledPackage {
  name: string;
  version: string;
  license: string;
  files: Array<{ name: string; text: string }>;
}

const LICENCE_FILE: RegExp = /^(licen[cs]e|copying|notice)/i;

/**
 * Finds the directory of the npm package a module belongs to.
 *
 * @param id - Module id as the bundler reports it.
 * @returns Package directory, or null for a first-party or virtual module.
 */
function findPackageDirectory(id: string): string | null {
  const file: string = id.split("?")[0].replaceAll("\\", "/");
  const index: number = file.lastIndexOf("/node_modules/");

  if (file.startsWith("\0") || index < 0) {
    return null;
  }

  const [scope, name] = file.slice(index + "/node_modules/".length).split("/");

  return `${file.slice(0, index)}/node_modules/${scope.startsWith("@") ? `${scope}/${name}` : scope}`;
}

/**
 * Reads the name, version and licence files of an npm package.
 *
 * A package without a licence file keeps only the licence its manifest declares.
 */
function readPackage(directory: string): IBundledPackage {
  const manifest: { name: string; version: string; license?: string } = JSON.parse(
    fs.readFileSync(path.join(directory, "package.json"), "utf8")
  );
  const files: Array<{ name: string; text: string }> = fs
    .readdirSync(directory)
    .filter((name: string) => LICENCE_FILE.test(name) && fs.statSync(path.join(directory, name)).isFile())
    .sort()
    .map((name: string) => ({ name, text: fs.readFileSync(path.join(directory, name), "utf8") }));

  return { name: manifest.name, version: manifest.version, license: manifest.license ?? "UNKNOWN", files };
}

/**
 * Creates a plugin that writes every npm package of the release bundle, with its licence texts, to a JSON file.
 *
 * It lists the packages the bundler used rather than the manifest's, since a transform can import a development
 * dependency. `cli/package/editor.mjs` in the repository root adds the file to the application's archive.
 *
 * @param output - Path of the JSON file, outside the bundle's directory, which Tauri embeds into the executable.
 */
export function npmLicensesPlugin(output: string): Plugin {
  // todo: Ship the licence of the Roboto font in `public/fonts/roboto/`. It is not a module, so this plugin never sees
  //  it, and the committed files name neither their release nor their licence.
  return {
    name: "xrf-npm-licenses",
    apply: "build",
    generateBundle() {
      const directories: Set<string> = new Set();

      for (const id of this.getModuleIds()) {
        const directory: string | null = findPackageDirectory(id);

        if (directory) {
          directories.add(directory);
        }
      }

      const packages: Array<IBundledPackage> = [...directories]
        .map(readPackage)
        .sort((left, right) => left.name.localeCompare(right.name) || left.version.localeCompare(right.version));

      for (const bundled of packages) {
        if (bundled.files.length === 0) {
          this.warn(`${bundled.name} ${bundled.version} publishes no licence file; listed as ${bundled.license}`);
        }
      }

      fs.mkdirSync(path.dirname(output), { recursive: true });
      fs.writeFileSync(output, JSON.stringify(packages, null, 2));
    },
  };
}
