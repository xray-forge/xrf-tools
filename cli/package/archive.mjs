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
// What a Git LFS pointer starts with: a checkout without `git lfs pull` leaves one in place of each binary.
const LFS_POINTER = Buffer.from("version https://git-lfs.github.com/spec/v1");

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
    throw new Error("Name the archive with --name, as the `cargo make package-*` tasks do");
  }

  return { profile: values.profile, name: values.name };
}

/**
 * Refuses to pack a resource tree where Git LFS pointers stand in for the files they name.
 *
 * @param {string} directory - A resource tree about to be packed.
 */
export function requireNoLfsPointers(directory) {
  const pointers = fs
    .readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => path.join(entry.parentPath, entry.name))
    .filter((file) => isLfsPointer(file));

  if (pointers.length > 0) {
    throw new Error(
      `Git LFS pointers stand in for resources, so run 'git lfs pull' and build again: ${pointers
        .map((file) => path.relative(REPOSITORY_ROOT, file))
        .join(", ")}`
    );
  }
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

/**
 * @param {string} file - A packed resource.
 * @returns {boolean} Whether it is a Git LFS pointer rather than the file it names.
 */
function isLfsPointer(file) {
  const head = Buffer.alloc(LFS_POINTER.length);
  const descriptor = fs.openSync(file, "r");

  try {
    return fs.readSync(descriptor, head, 0, head.length, 0) === head.length && head.equals(LFS_POINTER);
  } finally {
    fs.closeSync(descriptor);
  }
}
