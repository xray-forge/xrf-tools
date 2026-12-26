import { LTX_RULES } from "#/syntax.ltx.rules";
import { LUA_RULES } from "#/syntax.lua.rules";
import { SHADER_RULES } from "#/syntax.shader.rules";
import { ESyntaxLanguage, ISyntaxRule } from "#/syntax.types";
import { TYPESCRIPT_RULES } from "#/syntax.typescript.rules";
import { XML_RULES } from "#/syntax.xml.rules";

const SYNTAX_RULES: Record<ESyntaxLanguage, Array<ISyntaxRule>> = {
  [ESyntaxLanguage.PLAIN]: [],
  [ESyntaxLanguage.LTX]: LTX_RULES,
  [ESyntaxLanguage.LUA]: LUA_RULES,
  [ESyntaxLanguage.SHADER]: SHADER_RULES,
  [ESyntaxLanguage.TYPESCRIPT]: TYPESCRIPT_RULES,
  [ESyntaxLanguage.XML]: XML_RULES,
};

/**
 * Whether each language colours a line the same alone as inside its file.
 */
const LINE_LOCAL_SYNTAX: Readonly<Record<ESyntaxLanguage, boolean>> = {
  [ESyntaxLanguage.PLAIN]: true,
  [ESyntaxLanguage.LTX]: true,
  [ESyntaxLanguage.LUA]: false,
  [ESyntaxLanguage.SHADER]: false,
  [ESyntaxLanguage.TYPESCRIPT]: false,
  [ESyntaxLanguage.XML]: false,
};

/**
 * Returns the rules of a language, in order of precedence.
 *
 * @param language - Language to colour.
 * @returns The rules, empty for plain text.
 */
export function getSyntaxRules(language: ESyntaxLanguage): Array<ISyntaxRule> {
  return SYNTAX_RULES[language] ?? [];
}

/**
 * Returns whether a language can be coloured line by line, since none of its rules crosses a newline.
 *
 * @param language - Language to check.
 */
export function isLineLocalSyntax(language: ESyntaxLanguage): boolean {
  return LINE_LOCAL_SYNTAX[language] ?? false;
}
