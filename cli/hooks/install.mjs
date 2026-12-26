import * as cp from "node:child_process";
import * as path from "node:path";
import * as process from "node:process";

import husky from "husky";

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

const repositoryRoot = resolveRepositoryRoot();

// Sources unpacked outside a checkout have no hooks to install, and their install must still succeed.
if (repositoryRoot) {
  process.chdir(repositoryRoot);

  const hooks = path
    .relative(repositoryRoot, path.join(WORKSPACE_ROOT, "cli", ".husky"))
    .split(path.sep)
    .join("/");

  const failure = husky(hooks);

  // Only reported: a failed hook installation must not block CI or a first checkout.
  if (failure) {
    console.error(`xrf-tools: commit hooks are not installed (${failure}).`);
  }
}
