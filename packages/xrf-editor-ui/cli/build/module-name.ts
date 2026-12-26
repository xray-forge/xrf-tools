import * as path from "node:path";

/**
 * Token that the build replaces with the name of the module it appears in.
 */
export const MODULE_NAME_TOKEN: string = "__MODULE_NAME__";

const TOKEN_PATTERN: RegExp = new RegExp(String.raw`\b${MODULE_NAME_TOKEN}\b`, "g");

/**
 * Returns a module's name for logs: its base name without extensions, or its directory's name for an `index`.
 *
 * @param filename - Absolute path of the module being compiled.
 */
export function getModuleName(filename: string): string {
  const normalized: string = filename.replaceAll("\\", "/").split("?")[0];
  const base: string = path.basename(normalized).replace(/\.[cm]?[jt]sx?$/, "");

  return base === "index" ? path.basename(path.dirname(normalized)) : base;
}

/**
 * Replaces every module-name token in a module's source with the quoted module name.
 *
 * @param code - Source of the module.
 * @param filename - Absolute path of the module being compiled.
 * @returns Source with the tokens replaced, or the original when it has none.
 */
export function replaceModuleName(code: string, filename: string): string {
  if (!code.includes(MODULE_NAME_TOKEN)) {
    return code;
  }

  return code.replace(TOKEN_PATTERN, JSON.stringify(getModuleName(filename)));
}
