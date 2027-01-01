import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";
import { parseArgs } from "node:util";

import { REPOSITORY_ROOT } from "./licenses.mjs";

/**
 * Packs a shipped binary into its archive under `target/package/`.
 *
 * The archive holds an install's top level with no directory around it, so it extracts straight into a game install. It
 * is a zip on Windows and a gzipped tarball elsewhere, which keeps the executable bit.
 */
const WINDOWS = process.platform === "win32";

/**
 * Flat directory of an install's native libraries, as `InstallLayout` in `xrf-directories` reads it.
 */
export const BINARIES_DIRECTORY = "bin";
/**
 * Directory of an install's licences and notices.
 */
export const LICENSES_DIRECTORY = "licenses";
/**
 * Directory of an install's renderer shader sources, which the game and editor read before their embedded copies
 * (`ShaderOverrides` in `xrf-renderer-host`).
 */
const SHADERS_DIRECTORY = path.join("gamedata", "shaders", "xrf");
// Modules the renderer embeds, as its build script lists them.
const SHADER_SOURCES = path.join(REPOSITORY_ROOT, "crates", "xrf-renderer-features", "shaders");
const SHADER_EXTENSION = ".wgsl";
// First bytes of a Git LFS pointer, which a checkout without `git lfs pull` holds in place of each binary.
const LFS_POINTER = Buffer.from("version https://git-lfs.github.com/spec/v1");

/**
 * @typedef {object} PackageArguments
 * @property {string} profile - Cargo profile whose `target/<profile>/` holds the build.
 * @property {string} name - Archive's name, without its extension.
 */

/**
 * Parses a packaging script's arguments: `[--profile release] --name <archive>`.
 *
 * @returns {PackageArguments} The arguments.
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
 * Throws when a resource tree holds Git LFS pointers instead of the files they name.
 *
 * @param {string} directory - Resource tree about to be packed.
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
 * Copies the renderer's shader sources into an install's `gamedata/shaders/xrf/`, so modders see what they can
 * override.
 *
 * The paths mirror the embedded modules, and each file matches its embedded copy, so none changes the picture.
 *
 * @param {string} install - Top level of the install being packed.
 * @returns {number} The number of sources copied.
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
 * Packs an install into `target/package/<name>.zip` on Windows or `<name>.tar.gz` elsewhere, and prints its size.
 *
 * An earlier archive is replaced. The install is staged beside the archive and removed afterwards, also on failure.
 *
 * @param {string} name - Archive's name, without its extension.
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

    // Each top-level entry is named, so the archive has no staging directory around them.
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
 * @returns {boolean} Whether the file is a Git LFS pointer.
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
