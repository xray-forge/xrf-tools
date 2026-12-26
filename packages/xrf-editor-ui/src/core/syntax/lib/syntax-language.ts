import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { ESyntaxLanguage } from "@xrf/syntax";
import { Nullable } from "@xrf/types";

import { getXrayExtension } from "@/core/path/extension";

/**
 * Grammar of each highlighted extension; any other is shown as plain text.
 *
 * `.s` files live in `shaders/` but are Lua scripts that set up the render pipeline, and `.s_` is another spelling of
 * `.s`. `.cmd` batch files stay plain, since the game has only a few.
 */
const SYNTAX_LANGUAGE_BY_EXTENSION: Readonly<Partial<Record<EXrayExtension, ESyntaxLanguage>>> = {
  [EXrayExtension.LTX]: ESyntaxLanguage.LTX,
  [EXrayExtension.SCRIPT]: ESyntaxLanguage.LUA,
  [EXrayExtension.LUA]: ESyntaxLanguage.LUA,
  [EXrayExtension.S]: ESyntaxLanguage.LUA,
  [EXrayExtension.S_]: ESyntaxLanguage.LUA,
  [EXrayExtension.PS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.VS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.GS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.HS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.DS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.CS]: ESyntaxLanguage.SHADER,
  [EXrayExtension.H]: ESyntaxLanguage.SHADER,
  [EXrayExtension.HLSL]: ESyntaxLanguage.SHADER,
  [EXrayExtension.TS]: ESyntaxLanguage.TYPESCRIPT,
  [EXrayExtension.JSON]: ESyntaxLanguage.TYPESCRIPT,
  [EXrayExtension.XML]: ESyntaxLanguage.XML,
};

/**
 * Returns the grammar for a file from its extension, or `PLAIN` for one without a grammar.
 *
 * @param filename - Bare name or archive path, in either slash style.
 */
export function getSyntaxLanguage(filename: string): ESyntaxLanguage {
  const extension: Nullable<EXrayExtension> = getXrayExtension(filename);

  return (extension === null ? undefined : SYNTAX_LANGUAGE_BY_EXTENSION[extension]) ?? ESyntaxLanguage.PLAIN;
}
