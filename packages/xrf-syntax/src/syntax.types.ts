/**
 * Languages that can be coloured.
 */
export enum ESyntaxLanguage {
  PLAIN = "plain",
  LTX = "ltx",
  LUA = "lua",
  SHADER = "shader",
  TYPESCRIPT = "typescript",
  XML = "xml",
}

/**
 * Role of a span of text, which selects its colour.
 *
 * All grammars share one palette: `SECTION` is an LTX section header or an XML tag name, and `KEY` is an LTX key or an
 * XML attribute.
 */
export enum ESyntaxToken {
  PLAIN = "plain",
  COMMENT = "comment",
  STRING = "string",
  NUMBER = "number",
  KEYWORD = "keyword",
  TYPE = "type",
  DIRECTIVE = "directive",
  SECTION = "section",
  KEY = "key",
  OPERATOR = "operator",
}

/**
 * Coloured span of text. The joined `text` of a result equals the input.
 */
export interface ISyntaxSpan {
  token: ESyntaxToken;
  text: string;
}

/**
 * Rule of a grammar.
 *
 * `pattern` is regex source, because the rules of a language are combined into one expression. It must hold no
 * capturing groups, since the group index identifies the rule.
 */
export interface ISyntaxRule {
  token: ESyntaxToken;
  pattern: string;
}
