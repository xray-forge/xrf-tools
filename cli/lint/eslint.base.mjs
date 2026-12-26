import jsPlugin from "@eslint/js";
import eslintConfigPrettier from "eslint-config-prettier";
import { createTypeScriptImportResolver } from "eslint-import-resolver-typescript";
import importXPlugin, { flatConfigs as importXConfigs } from "eslint-plugin-import-x";
import jestPlugin from "eslint-plugin-jest";
import { configs as jsdocConfigs } from "eslint-plugin-jsdoc";
import sortKeysFixPlugin from "eslint-plugin-sort-keys-fix";
import unusedImportsPlugin from "eslint-plugin-unused-imports";
import globals from "globals";
import { configs as tsConfigs } from "typescript-eslint";

/**
 * Creates a lint layer that reports import cycles among `files`, resolving path aliases through the member's
 * `tsconfig`.
 *
 * Type-only imports do not count, since they do not exist at run time.
 *
 * @param {object} options - Scope of the check.
 * @param {Array<string>} options.files - Globs whose modules may not reach themselves again.
 * @param {Array<string>} [options.ignores] - Globs left out, such as tests.
 * @param {string} options.project - `tsconfig` that declares the aliases.
 * @returns {import("eslint").Linter.Config} The layer.
 */
export function createImportCycleLayer({ files, ignores = [], project }) {
  return {
    files,
    ignores,
    plugins: { "import-x": importXPlugin },
    settings: {
      // Extensions and parsers of TypeScript modules, which are not followed without them.
      ...importXConfigs.typescript.settings,
      "import-x/resolver-next": [createTypeScriptImportResolver({ project })],
    },
    rules: {
      "import-x/no-cycle": ["error", { ignoreExternal: true }],
    },
  };
}

/**
 * Creates a lint layer that reports imports crossing one of `zones`.
 *
 * Imports are resolved through the member's `tsconfig`, so an alias and a relative path to the same module follow the
 * same rule.
 *
 * @param {object} options - Scope and boundaries of the check.
 * @param {Array<string>} options.files - Globs to lint.
 * @param {string} options.project - `tsconfig` that declares the aliases.
 * @param {string} options.basePath - Directory the zones' paths start at.
 * @param {Array<{ target: string, from: string, except?: Array<string>, message: string }>} options.zones - Boundaries:
 *   modules under `target` may not import from under `from`, other than its `except` paths, which are relative to
 *   `from`.
 * @returns {import("eslint").Linter.Config} The layer.
 */
export function createRestrictedPathsLayer({ files, project, basePath, zones }) {
  return {
    files,
    plugins: { "import-x": importXPlugin },
    settings: {
      ...importXConfigs.typescript.settings,
      "import-x/resolver-next": [createTypeScriptImportResolver({ project })],
    },
    rules: {
      "import-x/no-restricted-paths": ["error", { basePath, zones }],
    },
  };
}

/**
 * Creates the ESLint configuration of a TypeScript workspace member.
 *
 * @param {string} rootDir - Member's directory, which typescript-eslint cannot infer once the root lints two members.
 * @param {...import("eslint").Linter.Config} layers - Layers the member adds to the shared rules.
 * @returns {Array<import("eslint").Linter.Config>} The member's complete configuration.
 */
export function createEslintConfig(rootDir, ...layers) {
  return [
    {
      ignores: ["target/**", "dist/**"],
    },
    jsPlugin.configs.recommended,
    ...tsConfigs.recommended,
    importXConfigs.recommended,
    importXConfigs.typescript,
    jestPlugin.configs["flat/style"],
    jsdocConfigs["flat/recommended"],
    {
      files: ["**/*.ts", "**/*.tsx", "**/*.js", "**/*.mjs", "**/*.cjs"],
      languageOptions: {
        globals: {
          ...globals.browser,
          ...globals.node,
        },
        parserOptions: {
          tsconfigRootDir: rootDir,
        },
      },
      plugins: {
        "sort-keys-fix": sortKeysFixPlugin,
        "unused-imports": unusedImportsPlugin,
      },
      rules: {
        "@typescript-eslint/no-misused-new": "off",
        "@typescript-eslint/array-type": ["error", { default: "generic" }],
        "@typescript-eslint/ban-ts-comment": "off",
        "@typescript-eslint/explicit-member-accessibility": ["error"],
        "@typescript-eslint/explicit-module-boundary-types": "off",
        "@typescript-eslint/no-empty-function": "off",
        // Replaces `no-empty-interface`, which this rule absorbed in typescript-eslint v8.
        "@typescript-eslint/no-empty-object-type": "off",
        "@typescript-eslint/no-explicit-any": "off",
        "@typescript-eslint/no-inferrable-types": "off",
        "@typescript-eslint/no-non-null-assertion": "off",
        // The jest and build tooling under `cli/` is CommonJS by necessity.
        "@typescript-eslint/no-require-imports": "off",
        // Turned off in favour of the `unused-imports` variant, which can also strip the import.
        "@typescript-eslint/no-unused-vars": "off",
        "unused-imports/no-unused-imports": "error",
        "unused-imports/no-unused-vars": [
          "error",
          {
            vars: "all",
            varsIgnorePattern: "^_",
            args: "none",
            reportUsedIgnorePattern: true,
          },
        ],
        "jsdoc/check-tag-names": "off",
        "jsdoc/tag-lines": [
          "error",
          "any",
          {
            startLines: 1,
            endLines: 0,
          },
        ],
        "jsdoc/require-jsdoc": "off",
        "jsdoc/require-param": "off",
        "jsdoc/require-param-description": "off",
        "jsdoc/require-param-type": "off",
        "jsdoc/require-returns": "off",
        "jsdoc/require-returns-type": "off",
        "jsdoc/require-yields": "off",
        "jsdoc/require-yields-type": "off",
        "array-element-newline": ["error", "consistent"],
        "arrow-parens": ["error", "always"],
        "arrow-spacing": "error",
        "brace-style": "error",
        camelcase: "off",
        "func-style": ["error", "declaration"],
        "no-inner-declarations": "off",
        "prefer-arrow-callback": "error",
        "sort-vars": "error",
        "sort-imports": [
          "error",
          {
            ignoreCase: true,
            ignoreDeclarationSort: true,
            ignoreMemberSort: false,
            allowSeparatedGroups: false,
          },
        ],
        eqeqeq: "error",
        "eol-last": ["error", "always"],
        "func-call-spacing": ["error", "never"],
        "function-paren-newline": "off",
        "import-x/default": "off",
        "import-x/no-unresolved": "off",
        "import-x/order": [
          "error",
          {
            alphabetize: { caseInsensitive: true, order: "asc" },
            // Relative specifiers share one rank, so they form one block below everything else.
            groups: ["builtin", "external", ["parent", "sibling", "index"]],
            "newlines-between": "always",
            // A member's own modules (its `@/` alias or `#/` package imports) sit between its dependencies and the
            // relative imports.
            pathGroups: [
              { group: "external", pattern: "@/**", position: "after" },
              { group: "external", pattern: "#/**", position: "after" },
            ],
            pathGroupsExcludedImportTypes: ["builtin"],
          },
        ],
        "key-spacing": ["error", { afterColon: true, beforeColon: false }],
        "keyword-spacing": "error",
        "linebreak-style": ["error", "unix"],
        "max-len": ["error", { code: 120, ignorePattern: "^import\\W.*" }],
        "no-constructor-return": "error",
        "no-duplicate-imports": "error",
        "no-multi-spaces": "error",
        "no-multiple-empty-lines": ["error", { max: 1, maxBOF: 1 }],
        "no-trailing-spaces": "error",
        "object-curly-newline": ["error", { consistent: true, multiline: true }],
        "object-curly-spacing": ["error", "always"],
        "object-property-newline": ["error", { allowAllPropertiesOnSameLine: true }],
        "padding-line-between-statements": [
          "error",
          { blankLine: "always", next: "return", prev: "*" },
          { blankLine: "always", next: ["const", "let", "var"], prev: "expression" },
          { blankLine: "always", next: "*", prev: ["const", "let", "var"] },
          { blankLine: "always", next: "*", prev: ["for", "if", "while", "do", "with"] },
          { blankLine: "always", next: ["function", "class"], prev: ["function", "class"] },
          { blankLine: "any", next: ["const", "let", "var"], prev: ["const", "let", "var"] },
        ],
        semi: "error",
        "space-in-parens": ["error", "never"],
        "spaced-comment": ["error", "always", { markers: ["/"] }],
        "template-tag-spacing": ["error", "never"],
        yoda: "error",
      },
    },
    ...layers,
    {
      // Accessibility modifiers are TypeScript syntax, so the rule cannot be satisfied in plain JavaScript.
      files: ["**/*.js", "**/*.mjs", "**/*.cjs"],
      rules: {
        "@typescript-eslint/explicit-member-accessibility": "off",
      },
    },
    {
      files: ["**/*.d.ts"],
      rules: {
        "unused-imports/no-unused-vars": "off",
      },
    },
    eslintConfigPrettier,
  ];
}
