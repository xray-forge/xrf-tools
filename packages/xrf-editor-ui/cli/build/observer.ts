import { type PluginObject, transformSync } from "@babel/core";
import createObserverPlugin from "babel-plugin-observing-components";

/**
 * Wraps the components of a `.tsx` module in `observer()`, for both Vite and Jest.
 *
 * Babel only parses decorators here; the compiler that runs next defines their behaviour.
 *
 * @param source - Module source before compilation.
 * @param filename - Module path, used to select component files.
 * @returns Transformed source, or the original for any other module.
 */
export function applyObserver(source: string, filename: string): string {
  if (!filename.endsWith(".tsx") || filename.includes("node_modules")) {
    return source;
  }

  const [observer, options] = createObserverPlugin({ importPath: "mobx-react-observer" });
  // The plugin declares Babel 7 AST types but runs with Babel 8.
  const observerPlugin = observer as unknown as PluginObject;
  const result = transformSync(source, {
    babelrc: false,
    configFile: false,
    filename,
    parserOpts: { plugins: ["jsx", "typescript", "decorators-legacy"] },
    plugins: [[() => observerPlugin, options]],
  });

  return result?.code ?? source;
}
