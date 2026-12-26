const path = require("node:path");

const { createJestConfig } = require("@xrf/toolchain/jest");

/**
 * Jest configuration with decorators for the session services, and with the package's IPC mocks replacing Tauri and the
 * loopback transport.
 */
module.exports = createJestConfig({
  rootDir: __dirname,
  hasDecorators: true,
  setupFilesAfterEnv: [path.resolve(__dirname, "./test/jest-setup.ts")],
});
