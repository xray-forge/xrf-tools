import { createEslintConfig } from "@xrf/toolchain/eslint";
import { createReactLayers, TESTING_LIBRARY_RESTRICTED_IMPORTS } from "@xrf/toolchain/eslint-react";

/**
 * Workspace rules with the React layers, without the Tailwind rules since nothing here is styled.
 */
export default createEslintConfig(import.meta.dirname, ...createReactLayers(), {
  files: ["**/*.ts", "**/*.tsx"],
  rules: {
    "no-restricted-imports": ["error", { paths: TESTING_LIBRARY_RESTRICTED_IMPORTS }],
  },
});
