const path = require("node:path");

/**
 * Workspace root, which holds the lockfile and `pnpm-workspace.yaml`.
 */
const WORKSPACE_ROOT = path.resolve(__dirname, "..");

/**
 * Workspace lockfile, which every transform cache key must cover.
 */
const LOCKFILE = path.join(WORKSPACE_ROOT, "pnpm-lock.yaml");

module.exports = { LOCKFILE, WORKSPACE_ROOT };
