const crypto = require("node:crypto");
const fs = require("node:fs");

const swcJest = require("@swc/jest");
const { LOCKFILE } = require("@xrf/toolchain/workspace");

const { replaceModuleName } = require("../build/module-name.ts");
const { applyObserver } = require("../build/observer.ts");

// The transforms and their locked dependencies affect the emitted code, so the cache key includes them.
const SELF_HASH = crypto
  .createHash("sha1")
  .update(fs.readFileSync(__filename))
  .update(fs.readFileSync(require.resolve("../build/module-name.ts")))
  .update(fs.readFileSync(require.resolve("../build/observer.ts")))
  .update(fs.readFileSync(LOCKFILE))
  .digest("hex")
  .slice(0, 12);

/**
 * Creates the swc options that compile a module after the observer transform.
 *
 * The observer plugin exists only for Babel and needs the source JSX, so it runs first, as in `vite.config.ts`.
 * Decorators need swc: Babel's legacy transform leaves `@Observable()` fields of services not reactive.
 */
function createSwcOptions(isTsx) {
  return {
    jsc: {
      parser: {
        syntax: "typescript",
        tsx: isTsx,
        decorators: true,
      },
      target: "es2022",
      transform: {
        decoratorMetadata: true,
        legacyDecorator: true,
        react: {
          development: true,
          runtime: "automatic",
        },
      },
    },
    module: { type: "commonjs" },
    sourceMaps: true,
  };
}

const tsxTransformer = swcJest.createTransformer(createSwcOptions(true));
const tsTransformer = swcJest.createTransformer(createSwcOptions(false));

module.exports = {
  process(source, filename, options) {
    const transformer = filename.endsWith(".tsx") ? tsxTransformer : tsTransformer;

    // Runs first, as `enforce: "pre"` does in Vite, so every later stage sees the name. It covers `.ts` files too.
    const named = replaceModuleName(source, filename);

    return transformer.process(applyObserver(named, filename), filename, options);
  },
  getCacheKey(source, filename, options) {
    const transformer = filename.endsWith(".tsx") ? tsxTransformer : tsTransformer;

    // The key of swc does not cover the shared transforms and their dependencies.
    return `${transformer.getCacheKey(source, filename, options)}-${SELF_HASH}`;
  },
};
