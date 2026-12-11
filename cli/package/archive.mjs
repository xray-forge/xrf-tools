import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";
import { parseArgs } from "node:util";

import { REPOSITORY_ROOT } from "./licenses.mjs";

/**
 * How a shipped binary becomes its archive under `target/package/`: an install's top level, staged and packed with no
 * directory around it, so it extracts straight into a game install; a zip on Windows and a gzipped tarball elsewhere,
 * which keeps the executable bit.
 */
const WINDOWS = process.platform === "win32";

/** The install's native libraries directory, flat, as `xrf-directories`' `InstallLayout` reads it. */
export const BINARIES_DIRECTORY = "bin";
/** The install's licence and notice directory. */
export const LICENSES_DIRECTORY = "licenses";
/**
 * Where the install holds the renderer's shader sources, which the game and editor read through the tree before their
 * embedded copies (`ShaderOverrides` in `xrf-renderer-host`).
 */
const SHADERS_DIRECTORY = path.join("gamedata", "shaders", "xrf");
// The modules the renderer embeds, as its build script lists them.
const SHADER_SOURCES = path.join(REPOSITORY_ROOT, "crates", "xrf-renderer", "shaders");
const SHADER_EXTENSION = ".wgsl";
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
 * Copies the renderer's shader sources into an install's `gamedata/shaders/xrf/`, mirroring the embedded module paths,
 * so a modder sees what can be overridden; each matches the copy the build embedded, so none overrides it.
 *
 * @param {string} install - The install's top level being packed.
 * @returns {number} How many sources were copied.
 */
export function copyShaderSources(install) {
  const target = path.join(install, SHADERS_DIRECTORY);

  fs.cpSync(SHADER_SOURCES, target, {
    recursive: true,
    filter: (source) => fs.statSync(source).isDirectory() || source.endsWith(SHADER_EXTENSION),
  });

  const count = fs
    .readdirSync(target, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile()).length;

  if (count === 0) {
    throw new Error(`No shader sources were found in '${path.relative(REPOSITORY_ROOT, SHADER_SOURCES)}'`);
  }

  return count;
}

/**
 * Packs an install's top level into `target/package/<name>.zip` on Windows or `<name>.tar.gz` elsewhere, replacing an
 * earlier one, and reports its size. The install is staged beside the archive and removed once packed or failed.
 *
 * @param {string} name - The archive's name, without its extension.
 * @param {(directory: string) => void} fill - Writes the install's top level into `directory`.
 * @returns {string} The archive's path.
 */
export function packArchive(name, fill) {
  const output = path.join(REPOSITORY_ROOT, "target", "package");
  const staging = path.join(output, name);
  const archive = path.join(output, `${name}${WINDOWS ? ".zip" : ".tar.gz"}`);

  fs.rmSync(staging, { recursive: true, force: true });
  fs.rmSync(archive, { force: true });
  fs.mkdirSync(staging, { recursive: true });

  try {
    fill(staging);

    // Each top-level entry is named, so the archive holds them with no directory of the staging's around them.
    const entries = fs.readdirSync(staging).sort();

    if (WINDOWS) {
      // Windows' own tar writes a zip for an archive named `.zip`.
      cp.execFileSync(
        path.join(process.env.SystemRoot ?? "C:\\Windows", "System32", "tar.exe"),
        ["-a", "-c", "-f", archive, "-C", staging, ...entries],
        { stdio: "inherit" }
      );
    } else {
      cp.execFileSync("tar", ["-czf", archive, "-C", staging, ...entries], { stdio: "inherit" });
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
