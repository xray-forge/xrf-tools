import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import { createEslintConfig, createImportCycleLayer, createRestrictedPathsLayer } from "@xrf/toolchain/eslint";
import { createReactLayers, TESTING_LIBRARY_RESTRICTED_IMPORTS } from "@xrf/toolchain/eslint-react";

const ROOT_DIR = path.resolve(import.meta.dirname, "..", "..");

/**
 * Directory name of every tool under `src/tools`.
 */
const TOOL_SLUGS = fs
  .readdirSync(path.join(ROOT_DIR, "src", "tools"), { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name);

/**
 * Ban on direct MUI and Emotion imports, which only `@xrf/ui` may use.
 */
const KIT_RESTRICTED_IMPORT_PATTERNS = [
  {
    group: ["@mui/**", "@emotion/**"],
    message:
      "MUI and Emotion are `@xrf/ui`'s to import. Take the name from the family that passes it through " +
      "(`@xrf/ui/button`, `/input`, `/overlay`, `/icons/<name>`, `/data-grid`, `/virtualizer`, ...), adding it " +
      "there if it is missing.",
  },
];

/**
 * Ban on the native dialog plugin, which only `core/path/native-dialog` may use.
 */
const NATIVE_DIALOG_RESTRICTED_IMPORT_PATTERN = {
  group: ["@tauri-apps/plugin-dialog"],
  message:
    "Ask through `@/core/path/native-dialog` (`askToOpen`, `askToOpenDirectory`, `askToSave`), which opens where " +
    "the path held leads and answers a plain path.",
};

/**
 * Files that may import the dialog plugin: its wrapper, and the tests and fixtures that mock it.
 */
const NATIVE_DIALOG_OWNERS = ["src/core/path/native-dialog.ts", "**/*.test.{ts,tsx}", "src/fixtures/**"];

/**
 * Creates a `no-restricted-imports` layer that also bans the native dialog plugin outside its owners.
 *
 * ESLint replaces a rule's options per matching layer instead of merging them, so a second layer repeats the patterns
 * without the dialog ban for the owners.
 *
 * @param layer - Layer to create.
 * @param layer.files - Files it covers.
 * @param layer.ignores - Files to leave out.
 * @param layer.patterns - Imports it restricts.
 * @returns Layer for all other files, then the layer for the dialog's owners.
 */
function restrictImports({ files, ignores = [], patterns }) {
  return [
    {
      files,
      ignores: [...ignores, ...NATIVE_DIALOG_OWNERS],
      rules: toRestrictedImportsRule([...patterns, NATIVE_DIALOG_RESTRICTED_IMPORT_PATTERN]),
    },
    {
      // An inner list matches a file only when every glob in it does.
      files: files.flatMap((glob) => NATIVE_DIALOG_OWNERS.map((owner) => [glob, owner])),
      ignores,
      rules: toRestrictedImportsRule(patterns),
    },
  ];
}

/**
 * Creates the rule entry that restricts `patterns` as well as the testing library's paths.
 */
function toRestrictedImportsRule(patterns) {
  return {
    "no-restricted-imports": ["error", { paths: TESTING_LIBRARY_RESTRICTED_IMPORTS, patterns }],
  };
}

/**
 * Flat configuration of the desktop frontend: the workspace rules, the React and Tailwind layers, and this
 * application's import and colour boundaries.
 */
export default createEslintConfig(
  ROOT_DIR,
  ...createReactLayers({
    tailwindStylesheet: fileURLToPath(import.meta.resolve("@xrf/ui/theme/tailwind.css")),
    // The theme declares `monospace`; `workspace` is only a marker that a parent selects on.
    customClassNames: ["monospace", "workspace"],
    effectHooks: "^useShell(Panels|Menus)$",
  }),
  ...restrictImports({
    files: ["**/*.ts", "**/*.tsx", "**/*.js", "**/*.mjs", "**/*.cjs"],
    patterns: KIT_RESTRICTED_IMPORT_PATTERNS,
  }),
  ...restrictImports({
    files: ["src/core/**/*.{ts,tsx}"],
    // Integration tests may compose shared components with tool services.
    ignores: ["**/*.test.{ts,tsx}"],
    patterns: [
      ...KIT_RESTRICTED_IMPORT_PATTERNS,
      {
        group: ["@/tools", "@/tools/**"],
        message: "Core must not depend on tools. Inject tool behavior at the composition root.",
      },
    ],
  }),
  createImportCycleLayer({
    files: ["src/core/**/*.{ts,tsx}"],
    // Tests may import any domain; only shipped modules must load in one order.
    ignores: ["**/*.test.{ts,tsx}"],
    project: path.join(ROOT_DIR, "tsconfig.app.json"),
  }),
  createRestrictedPathsLayer({
    files: ["src/tools/**/*.{ts,tsx}"],
    project: path.join(ROOT_DIR, "tsconfig.app.json"),
    basePath: ROOT_DIR,
    // Paths are resolved, so a relative `../other-tool/...` import is checked like an `@/tools/...` alias.
    zones: TOOL_SLUGS.map((slug) => ({
      target: `./src/tools/${slug}`,
      from: "./src/tools",
      except: [`./${slug}`],
      message:
        "A tool must not depend on another tool. Move what both need to `core/`, or register it at the composition " +
        "root.",
    })),
  }),
  {
    // Colours belong to the theme in `@xrf/ui`, which tests their contrast on every surface.
    files: ["src/**/*.{ts,tsx}"],
    ignores: ["**/*.test.{ts,tsx}"],
    rules: {
      "no-restricted-syntax": [
        "error",
        {
          selector: String.raw`Literal[value=/#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\b/]`,
          message:
            "Raw colour outside the theme. Use a palette path or a theme token, so the value stays inside the " +
            "contrast rules the tokens define.",
        },
        {
          selector: String.raw`TemplateElement[value.raw=/#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})\b/]`,
          message:
            "Raw colour outside the theme. Use a palette path or a theme token, so the value stays inside the " +
            "contrast rules the tokens define.",
        },
      ],
    },
  },
  ...restrictImports({
    files: ["src/lib/**/*.{ts,tsx}"],
    ignores: ["**/*.test.{ts,tsx}"],
    patterns: [
      ...KIT_RESTRICTED_IMPORT_PATTERNS,
      {
        group: ["@/core", "@/core/**", "@/tools", "@/tools/**"],
        message: "Library utilities must not depend on core or tools. Move domain behavior to its owner.",
      },
    ],
  })
);
