import { ESyntaxToken, ISyntaxRule } from "#/syntax.types";

/**
 * Rules of X-Ray LTX configs.
 *
 * Unlike plain ini, a section header lists parent sections after a colon (`[wpn_ak74]:wpn_base`), and `#include` adds
 * another file.
 */
export const LTX_RULES: Array<ISyntaxRule> = [
  { token: ESyntaxToken.COMMENT, pattern: "(?:;|//)[^\\n]*" },
  { token: ESyntaxToken.DIRECTIVE, pattern: "^[ \\t]*#[A-Za-z_]+" },
  { token: ESyntaxToken.SECTION, pattern: "^[ \\t]*\\[[^\\]\\n]*\\]" },
  // Text after `]:` on a section line names parent sections.
  { token: ESyntaxToken.TYPE, pattern: "(?<=\\]:)[^;\\n]*" },
  { token: ESyntaxToken.STRING, pattern: '"[^"\\n]*"' },
  // A key is the text before the `=` on its line.
  { token: ESyntaxToken.KEY, pattern: "^[ \\t]*[A-Za-z_$][^=;\\n]*?(?=[ \\t]*=)" },
  { token: ESyntaxToken.NUMBER, pattern: "\\b\\d+(?:\\.\\d+)?\\b" },
  { token: ESyntaxToken.OPERATOR, pattern: "[=,:]" },
];
