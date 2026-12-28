import { createEslintConfig } from "@xrf/toolchain/eslint";

export default [
  // Written and removed during a build.
  { ignores: [".vitepress/.temp/**"] },
  ...createEslintConfig(import.meta.dirname),
];
