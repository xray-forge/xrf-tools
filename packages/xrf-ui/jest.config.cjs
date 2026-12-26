const path = require("node:path");

const { createJestConfig } = require("@xrf/toolchain/jest");

/**
 * Workspace base for TSX under jsdom, with the jsdom polyfills and the kit's own setup.
 */
module.exports = createJestConfig({
  rootDir: __dirname,
  hasJsx: true,
  moduleNameMapper: {
    "\\.css$": require.resolve("@xrf/toolchain/jest-asset-stub"),
  },
  setupFiles: [require.resolve("@xrf/toolchain/jest-jsdom-globals")],
  setupFilesAfterEnv: [path.resolve(__dirname, "./test/jest-setup.ts")],
  testEnvironment: "jsdom",
});
