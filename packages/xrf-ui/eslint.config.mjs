import { fileURLToPath } from "node:url";

import { createEslintConfig } from "@xrf/toolchain/eslint";
import { createReactLayers, TESTING_LIBRARY_RESTRICTED_IMPORTS } from "@xrf/toolchain/eslint-react";

/**
 * Workspace rules with the React and Tailwind layers.
 *
 * Unlike the application, this package may import MUI and Emotion and state raw colours.
 */
export default createEslintConfig(
  import.meta.dirname,
  ...createReactLayers({
    tailwindStylesheet: fileURLToPath(new URL("./src/theme/root/tailwind.css", import.meta.url)),
    customClassNames: ["monospace"],
  }),
  {
    files: ["**/*.ts", "**/*.tsx"],
    rules: {
      "no-restricted-imports": ["error", { paths: TESTING_LIBRARY_RESTRICTED_IMPORTS }],
    },
  }
);
