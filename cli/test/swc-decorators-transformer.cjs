const swcJest = require("@swc/jest");

/**
 * Jest transformer that compiles a member's TypeScript with `experimentalDecorators` semantics, as the app's bundler
 * does.
 *
 * Wirestate's `@Observable()` fields and decorated flow methods work as in the app only with these, not with the
 * standard decorators.
 */
module.exports = swcJest.createTransformer({
  jsc: {
    parser: {
      syntax: "typescript",
      tsx: false,
      decorators: true,
    },
    target: "es2022",
    transform: {
      decoratorMetadata: true,
      legacyDecorator: true,
    },
  },
  module: { type: "commonjs" },
  sourceMaps: true,
});
