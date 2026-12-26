import { ESyntaxLanguage, highlightSyntax, ISyntaxSpan } from "@xrf/syntax";

/**
 * Colours one line of LTX text by lexical rules alone.
 *
 * No LTX rule spans a line break, so a line alone gets the same spans as in its file. Header and include lines also
 * need the backend's structure, so a caller replaces their spans.
 *
 * @param line - Source line, without its terminator.
 * @returns Spans whose texts join back into the line.
 */
export function toLexicalLine(line: string): Array<ISyntaxSpan> {
  return highlightSyntax(line, ESyntaxLanguage.LTX);
}
