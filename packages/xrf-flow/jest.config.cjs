const { createJestConfig } = require("@xrf/toolchain/jest");

/**
 * Workspace base config with decorators enabled.
 */
module.exports = createJestConfig({ rootDir: __dirname, hasDecorators: true });
