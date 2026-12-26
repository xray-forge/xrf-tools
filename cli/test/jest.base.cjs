const path = require("node:path");

/**
 * Patterns of the packages published only as ES modules, which jest compiles to CommonJS: `@xyflow` and the d3 modules
 * it loads.
 */
const ESM_ONLY_PACKAGES = ["@xyflow", "d3-[^/]+"];

/**
 * Pattern of the `node_modules` files left uncompiled: all but the ESM-only packages.
 *
 * It matches both pnpm's store (`.pnpm/<name>@<version>/...`) and the package's own directory inside it.
 */
const TRANSFORM_IGNORE_PATTERN = `/node_modules/(?!\\.pnpm/|(?:${ESM_ONLY_PACKAGES.join("|")})/)`;

/**
 * Pattern of the files a member's transformer compiles: its TypeScript and TSX, and the `.js` and `.mjs` of the
 * ESM-only packages.
 *
 * A member with its own transformer uses this pattern as its key, so those packages still compile.
 */
const SOURCE_PATTERN = "^.+\\.m?[jt]sx?$";

/**
 * Returns the path of the transformer that a member's source needs.
 *
 * @param {boolean} hasDecorators - Whether the source uses TypeScript's legacy decorators.
 * @param {boolean} hasJsx - Whether the source holds TSX components.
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
 * Creates the Jest configuration of a TypeScript workspace member.
 *
 * @param {{ rootDir: string, hasDecorators?: boolean, hasJsx?: boolean } & import("jest").Config} options - Member's
 *   root, whether its source uses legacy decorators or holds TSX components, and overrides of the configuration.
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
