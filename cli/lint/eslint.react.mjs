import { fixupConfigRules } from "@eslint/compat";
import reactPlugin from "eslint-plugin-react";
import reactHooksPlugin from "eslint-plugin-react-hooks";
import tailwindPlugin from "eslint-plugin-tailwindcss";

/**
 * Imports a React member's tests may not use.
 *
 * Each member adds them to its own `no-restricted-imports` paths, since a later block that sets the rule replaces an
 * earlier one whole.
 */
export const TESTING_LIBRARY_RESTRICTED_IMPORTS = [
  {
    name: "@testing-library/react",
    importNames: ["screen"],
    message:
      "Query through the render result instead: `const { findByRole } = renderWithProviders(...)`. " +
      "`screen` searches the whole document, so a test cannot say which render it is asserting on.",
  },
];

/**
 * Creates the lint layers of a React member, with the Tailwind rules when it has a stylesheet.
 *
 * @param {{ tailwindStylesheet?: string, customClassNames?: Array<string>, effectHooks?: string }} [options] -
 *   Stylesheet that declares the Tailwind theme, plain class names the member declares itself, and a pattern of its own
 *   hooks that take dependency lists.
 * @returns {Array<import("eslint").Linter.Config>} The layers, to pass to `createEslintConfig`.
 */
export function createReactLayers({ tailwindStylesheet, customClassNames = [], effectHooks } = {}) {
  const reactLayers = [
    ...fixupConfigRules(reactPlugin.configs.flat.recommended),
    {
      files: ["**/*.ts", "**/*.tsx", "**/*.js", "**/*.mjs", "**/*.cjs"],
      settings: {
        react: { version: "detect" },
      },
      plugins: {
        "react-hooks": reactHooksPlugin,
      },
      rules: {
        "react/jsx-curly-brace-presence": [
          "error",
          {
            props: "always",
            children: "never",
            propElementValues: "always",
          },
        ],
        "react/jsx-key": ["error", { checkFragmentShorthand: true }],
        "react/jsx-no-undef": "off",
        "react/no-unknown-property": "off",
        "react/prop-types": "off",
        "react/react-in-jsx-scope": "off",
        "react-hooks/exhaustive-deps": ["warn", effectHooks ? { additionalHooks: effectHooks } : {}],
        "react-hooks/rules-of-hooks": "error",
      },
    },
  ];

  if (!tailwindStylesheet) {
    return reactLayers;
  }

  return [
    ...reactLayers,
    {
      // A class name absent from `@theme` generates no CSS, and nothing else reports it.
      files: ["src/**/*.tsx"],
      plugins: { tailwindcss: tailwindPlugin },
      settings: { tailwindcss: { cssConfigPath: tailwindStylesheet } },
      rules: {
        "tailwindcss/classnames-order": "warn",
        "tailwindcss/no-contradicting-classname": "error",
        "tailwindcss/no-custom-classname": ["error", { whitelist: customClassNames }],
      },
    },
    {
      // A test names a class to check that the prop reaches the DOM, not to style anything.
      files: ["src/**/*.test.tsx"],
      rules: {
        "tailwindcss/no-custom-classname": "off",
      },
    },
  ];
}
