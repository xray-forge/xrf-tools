import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";
import { parseArgs } from "node:util";

import { REPOSITORY_ROOT } from "./licenses.mjs";

/**
 * How a shipped binary becomes its archive under `target/package/`: one folder, staged and packed, a zip on Windows and
 * a gzipped tarball elsewhere, which keeps the executable bit.
 */
const WINDOWS = process.platform === "win32";

/**
 * @typedef {object} PackageArguments
 * @property {string} profile - The Cargo profile whose `target/<profile>/` holds the build.
 * @property {string} name - The archive's name, without its extension.
 */

/**
 * @returns {PackageArguments} What a packaging script was asked for: `[--profile release] --name <archive>`.
 */
export function parsePackageArguments() {
  const { values } = parseArgs({
    options: {
      profile: { type: "string", default: "release" },
      name: { type: "string" },
    },
  });

  if (!values.name) {
    throw new Error("Name the archive with --name, as `cargo make package-cli` and `package-editor` do");
  }

  return { profile: values.profile, name: values.name };
}

/**
 * Packs one folder into `target/package/<name>.zip` on Windows or `<name>.tar.gz` elsewhere, replacing an earlier one,
 * and reports its size. The folder is staged beside the archive and removed once packed or failed.
 *
 * @param {string} name - The archive's name, without its extension.
 * @param {string} folder - The one folder the archive holds.
 * @param {(directory: string) => void} fill - Writes the folder's contents into `directory`.
 * @returns {string} The archive's path.
 */
export function packArchive(name, folder, fill) {
  const output = path.join(REPOSITORY_ROOT, "target", "package");
  const staging = path.join(output, name);
  const archive = path.join(output, `${name}${WINDOWS ? ".zip" : ".tar.gz"}`);

  fs.rmSync(staging, { recursive: true, force: true });
  fs.rmSync(archive, { force: true });
  fs.mkdirSync(path.join(staging, folder), { recursive: true });

  try {
    fill(path.join(staging, folder));

    if (WINDOWS) {
      // Windows' own tar writes a zip for an archive named `.zip`.
      cp.execFileSync(
        path.join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"),
        ["-a", "-c", "-f", archive, "-C", staging, folder],
        { stdio: "inherit" }
      );
    } else {
      cp.execFileSync("tar", ["-czf", archive, "-C", staging, folder], { stdio: "inherit" });
    }
  } finally {
    fs.rmSync(staging, { recursive: true, force: true });
  }

  const megabytes = (fs.statSync(archive).size / (1024 * 1024)).toFixed(1);

  console.info(`${path.relative(REPOSITORY_ROOT, archive)}: ${megabytes} MB`);

  return archive;
}
