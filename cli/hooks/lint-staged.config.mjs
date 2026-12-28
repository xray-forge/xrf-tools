/**
 * ESLint command the commit hook runs over the staged sources of every TypeScript member.
 */
const ESLINT = [
  "eslint",
  "--max-warnings 0",
  "--cache",
  "--cache-location target/eslint/cache-staged.json",
  "--cache-strategy content",
  "--fix",
].join(" ");

export default {
  "{cli,packages}/**/*.{cjs,js,mjs,ts,tsx}": ["prettier --write", ESLINT],
  "packages/xrf-docs/**/*.{css,md,vue}": "prettier --write",
};
