import { createRequire } from "node:module";
import * as path from "node:path";

import { default as tailwindcss } from "@tailwindcss/vite";
import { default as react } from "@vitejs/plugin-react";
import { wirestate } from "@wirestate/dev/vite";
import { defineConfig, normalizePath, type Plugin, runnerImport } from "vite";
import { default as inlineSource } from "vite-plugin-inline-source";

import { devCspPlugin } from "./cli/build/dev-csp.ts";
import { npmLicensesPlugin } from "./cli/build/licenses.ts";
import { replaceModuleName } from "./cli/build/module-name.ts";
import { applyObserver } from "./cli/build/observer.ts";
import { default as manifest } from "./package.json" with { type: "json" };

/**
 * Creates a plugin that inlines the first-paint theme styles into `index.html`.
 */
function preloadThemePlugin(): Plugin {
  // The preload module is used directly, since the family's index also loads `ThemeRoot` and its stylesheets.
  const family: string = createRequire(path.resolve(import.meta.dirname, "package.json")).resolve("@xrf/ui/theme/root");
  const entry: string = normalizePath(path.join(path.dirname(family), "preload.ts"));
  let files: ReadonlySet<string> = new Set([entry]);
  let css: Promise<string> | null = null;

  async function load(): Promise<string> {
    const { module, dependencies } = await runnerImport<{ getPreloadThemeCss: () => string }>(entry);

    files = new Set([entry, ...dependencies.map(normalizePath)]);

    return module.getPreloadThemeCss();
  }

  return {
    name: "xrf-preload-theme",
    configureServer(server) {
      // HMR does not replace the inlined styles, so a changed theme reloads the page.
      server.watcher.on("change", (file: string) => {
        if (files.has(normalizePath(file))) {
          css = null;
          server.ws.send({ type: "full-reload" });
        }
      });
    },
    transformIndexHtml: {
      order: "pre",
      handler: async () => {
        css ??= load().catch((error: unknown) => {
          css = null;
          throw error;
        });

        return [{ tag: "style", children: await css, injectTo: "head" }];
      },
    },
  };
}

/**
 * Creates a plugin that replaces `__MODULE_NAME__` with the source file's name before anything else compiles it.
 *
 * `cli/test/transformer.cjs` uses the same function, so names match in Vite, Jest and the release bundle.
 */
function moduleNamePlugin(): Plugin {
  return {
    name: "xrf-module-name",
    enforce: "pre",
    transform(code, id) {
      const replaced: string = replaceModuleName(code, id);

      return replaced === code ? null : { code: replaced, map: null };
    },
  };
}

function reactObserverPlugin(): Plugin {
  return {
    name: "mobx-react-observer-tsx",
    enforce: "pre",
    transform(code, id) {
      const transformed: string = applyObserver(code, id);

      return transformed === code ? null : { code: transformed, map: null };
    },
  };
}

function getInitialVendorChunk(id: string): string | null {
  const normalized: string = id.replaceAll("\\", "/");

  if (normalized.includes("/node_modules/")) {
    if (
      normalized.includes("/node_modules/react") ||
      normalized.includes("/node_modules/scheduler") ||
      normalized.includes("/node_modules/@wirestate/")
    ) {
      return "vendor-core";
    }

    if (normalized.includes("/node_modules/@mui/") || normalized.includes("/node_modules/@emotion/")) {
      return "vendor-mui";
    }

    return "vendor";
  }

  return null;
}

/**
 * Returns whether devtools skip a source in console links and stacks: a dependency or the logger, which wraps
 * `console`.
 *
 * Only the dev server uses it, since the release build writes no source maps.
 */
function isIgnoredInDevtools(sourcePath: string): boolean {
  const normalized: string = normalizePath(sourcePath);

  return normalized.includes("/node_modules/") || normalized.includes("/packages/xrf-logging/src/");
}

// https://vitejs.dev/config/
export default defineConfig({
  root: path.resolve(import.meta.dirname, "./src"),
  publicDir: path.resolve(import.meta.dirname, "./public"),
  cacheDir: path.resolve(import.meta.dirname, "./node_modules/.vite"),
  define: {
    __REPOSITORY_URL__: JSON.stringify(manifest.repository.url),
  },
  plugins: [
    devCspPlugin(),
    moduleNamePlugin(),
    preloadThemePlugin(),
    wirestate(),
    tailwindcss(),
    inlineSource({ optimizeJs: true }),
    react(),
    reactObserverPlugin(),
    npmLicensesPlugin(path.resolve(import.meta.dirname, "./target/licenses/npm-packages.json")),
  ],
  build: {
    // Kept apart from the tool caches in `target/`: Tauri embeds this whole directory, and the build empties it.
    outDir: path.resolve(import.meta.dirname, "./target/dist"),
    emptyOutDir: true,
    rolldownOptions: {
      // A module-level directive in a dependency, such as `"use no memo"`, only affects a compiler pass this build does
      // not run, so its warning is dropped. Warnings about our own modules stay.
      onLog(level, log, handler) {
        if (log.code === "MODULE_LEVEL_DIRECTIVE" && normalizePath(log.id ?? log.message).includes("/node_modules/")) {
          return;
        }

        handler(level, log);
      },
      output: {
        codeSplitting: {
          groups: [
            {
              name: getInitialVendorChunk,
              debugName: "initial-vendor",
              test: /node_modules[\\/]/,
              tags: ["$initial" as const],
              minSize: 50_000,
            },
          ],
        },
      },
    },
  },
  resolve: {
    alias: {
      "@": path.resolve(import.meta.dirname, "./src"),
    },
  },
  // Tauri options, which apply only to `tauri dev` and `tauri build`.
  // 1. Keep Rust errors visible.
  clearScreen: false,
  // 2. Tauri expects a fixed port, so fail when it is taken.
  server: {
    port: 1420,
    strictPort: true,
    sourcemapIgnoreList: isIgnoredInDevtools,
    watch: {
      // 3. Do not watch `src-tauri`.
      ignored: ["**/src-tauri/**"],
    },
  },
});
