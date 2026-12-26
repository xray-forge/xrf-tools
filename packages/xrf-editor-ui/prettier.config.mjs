import { fileURLToPath } from "node:url";

import base from "@xrf/toolchain/prettier";

/**
 * Workspace formatting with Tailwind class ordering.
 *
 * Both paths resolve from this file, since the commit hook runs Prettier from the workspace root.
 *
 * @type {import("prettier").Config}
 */
export default {
  ...base,
  plugins: [fileURLToPath(import.meta.resolve("prettier-plugin-tailwindcss"))],
  tailwindStylesheet: fileURLToPath(import.meta.resolve("@xrf/ui/theme/tailwind.css")),
};
