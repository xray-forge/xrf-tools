import * as cp from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import * as process from "node:process";

/**
 * Installs the repository's git hooks; the workspace root's `pnpm install` runs it.
 */
const WORKSPACE_ROOT = path.resolve(import.meta.dirname, "..", "..");

/**
 * @returns {string | null} absolute working tree root, or null outside a git checkout
 */
function resolveRepositoryRoot() {
  try {
    return cp
      .execFileSync("git", ["rev-parse", "--show-toplevel"], {
        cwd: WORKSPACE_ROOT,
        encoding: "utf8",
        stdio: ["ignore", "pipe", "ignore"],
      })
      .trim();
  } catch {
    return null;
  }
}

/**
 * @returns {Promise<((directory: string) => string) | null>} husky's installer, or null when it is not installed
 */
async function loadHusky() {
  try {
    return (await import("husky")).default;
  } catch (error) {
    if (error.code === "ERR_MODULE_NOT_FOUND") {
      return null;
    }

    throw error;
  }
}

/**
 * Makes every generated hook executable, since git skips one that is not and husky sets the mode only of files it
 * creates, not of those it overwrites.
 *
 * @param {string} directory - directory husky generates the hooks in
 */
function makeExecutable(directory) {
  for (const name of fs.readdirSync(directory)) {
    fs.chmodSync(path.join(directory, name), 0o755);
  }
}

const repositoryRoot = resolveRepositoryRoot();

// Sources unpacked outside a checkout have no hooks to install, and their install must still succeed.
if (repositoryRoot) {
  process.chdir(repositoryRoot);

  const hooks = path
    .relative(repositoryRoot, path.join(WORKSPACE_ROOT, "cli", ".husky"))
    .split(path.sep)
    .join("/");

  // An install filtered to one package runs this script too, without the package that brings husky.
  const husky = await loadHusky();
  const failure = husky ? husky(hooks) : "husky is not part of this install";

  // Only reported: a failed hook installation must not block CI or a first checkout.
  if (failure) {
    console.error(`xrf-tools: commit hooks are not installed (${failure}).`);
  } else {
    makeExecutable(path.join(hooks, "_"));
  }
}
