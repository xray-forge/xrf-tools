const path = require("node:path");

const { createJestConfig } = require("@xrf/toolchain/jest");

/**
 * Workspace base config for TSX under jsdom, with its missing browser APIs filled in and the package's own setup.
 */
module.exports = createJestConfig({
  rootDir: __dirname,
  hasJsx: true,
  setupFiles: [require.resolve("@xrf/toolchain/jest-jsdom-globals")],
  setupFilesAfterEnv: [path.resolve(__dirname, "./test/jest-setup.ts")],
  testEnvironment: "jsdom",
});
