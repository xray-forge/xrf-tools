const swcJest = require("@swc/jest");

/**
 * Jest transformer that compiles a member's TypeScript as its bundler does, with no application transforms.
 */
module.exports = swcJest.createTransformer({
  jsc: {
    parser: {
      syntax: "typescript",
      tsx: false,
    },
    target: "es2022",
  },
  module: { type: "commonjs" },
  sourceMaps: true,
});
