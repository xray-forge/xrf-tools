const { createJestConfig } = require("./test/jest.base.cjs");

/** The scripts here are ES modules Node runs as they are, so jest loads them so too: `test` passes Node's flag for it. */
module.exports = createJestConfig({
  rootDir: __dirname,
  testMatch: ["<rootDir>/**/*.test.mjs"],
  transform: {},
});
