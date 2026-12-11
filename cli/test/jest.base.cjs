const path = require("node:path");

/**
 * Patterns for package scopes or names published only as ES modules, which jest compiles to CommonJS as it does the
 * workspace's own source: `@xyflow` and the d3 modules its system layer loads. Everything else under `node_modules`
 * is left as published.
 */
const ESM_ONLY_PACKAGES = ["@xyflow", "d3-[^/]+"];

/**
 * Skips `node_modules` except the ESM-only packages, matched both in pnpm's store (`.pnpm/<name>@<version>/...`) and
 * at the package's own directory inside it.
 */
const TRANSFORM_IGNORE_PATTERN = `/node_modules/(?!\\.pnpm/|(?:${ESM_ONLY_PACKAGES.join("|")})/)`;

/**
 * The files a member's transformer compiles: its TypeScript and TSX, and the `.js` and `.mjs` of the ESM-only packages.
 * A member replacing the transformer keys its own with this, so those packages still compile.
 */
const SOURCE_PATTERN = "^.+\\.m?[jt]sx?$";

/**
 * Picks the compile a member's source needs.
 *
 * @param {boolean} hasDecorators - Whether its source uses TypeScript's legacy decorators.
 * @param {boolean} hasJsx - Whether its source holds TSX components.
 * @returns {string} The transformer's path.
 */
function getTransformer(hasDecorators, hasJsx) {
  if (hasDecorators && hasJsx) {
    throw new Error("No transformer compiles both legacy decorators and JSX for a package; add one when needed.");
  }

  if (hasDecorators) {
    return path.resolve(__dirname, "./swc-decorators-transformer.cjs");
  }

  return path.resolve(__dirname, hasJsx ? "./swc-react-transformer.cjs" : "./swc-transformer.cjs");
}

/**
 * Jest configuration every TypeScript member of the workspace starts from.
 *
 * @param {{ rootDir: string, hasDecorators?: boolean, hasJsx?: boolean } & import("jest").Config} options - The
 *   member's root, whether its source uses TypeScript's legacy decorators or holds TSX components, and its overrides.
 * @returns {import("jest").Config} The member's configuration.
 */
function createJestConfig({ rootDir, hasDecorators = false, hasJsx = false, ...overrides }) {
  return {
    cacheDirectory: "<rootDir>/target/jest-cache",
    clearMocks: true,
    coverageDirectory: "<rootDir>/target/coverage-report",
    coveragePathIgnorePatterns: ["/node_modules/"],
    maxWorkers: "50%",
    rootDir,
    roots: ["<rootDir>"],
    testEnvironment: "node",
    testMatch: ["<rootDir>/src/**/*.test.{ts,tsx}"],
    transform: {
      [SOURCE_PATTERN]: getTransformer(hasDecorators, hasJsx),
    },
    transformIgnorePatterns: [TRANSFORM_IGNORE_PATTERN],
    verbose: true,
    workerIdleMemoryLimit: "512MB",
    ...overrides,
  };
}

module.exports = { createJestConfig, SOURCE_PATTERN };
