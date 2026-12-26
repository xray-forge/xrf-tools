import { ESyntaxToken, ISyntaxRule } from "#/syntax.types";

/**
 * Rules of XML, for configs, UI layouts and dialogs.
 *
 * An attribute is found by the `=` after it, so `word=` in text content is coloured as one too.
 */
export const XML_RULES: Array<ISyntaxRule> = [
  { token: ESyntaxToken.COMMENT, pattern: "<!--[\\s\\S]*?-->" },
  { token: ESyntaxToken.DIRECTIVE, pattern: "<[!?][\\s\\S]*?>" },
  { token: ESyntaxToken.SECTION, pattern: "</?[A-Za-z_][\\w:.\\-]*" },
  { token: ESyntaxToken.STRING, pattern: "\"[^\"]*\"|'[^']*'" },
  { token: ESyntaxToken.KEY, pattern: "[A-Za-z_][\\w:.\\-]*(?=\\s*=)" },
  { token: ESyntaxToken.OPERATOR, pattern: "/?>|=" },
];
