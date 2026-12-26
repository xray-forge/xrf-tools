const { createJestConfig } = require("./test/jest.base.cjs");

/**
 * Jest configuration of these scripts, loaded as native ES modules; the `test` script passes the Node flag that needs.
 */
module.exports = createJestConfig({
  rootDir: __dirname,
  testMatch: ["<rootDir>/**/*.test.mjs"],
  transform: {},
});
