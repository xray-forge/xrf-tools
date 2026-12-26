import { EMPTY_ARRAY } from "@xrf/collections";
import { ESyntaxLanguage, ESyntaxToken, highlightSyntax, isLineLocalSyntax, ISyntaxSpan } from "@xrf/syntax";
import { Nullable } from "@xrf/types";

import { ICodeLine, ICodeLineSource } from "./code-line";

/**
 * Longest text, in characters, that is coloured by a grammar that is not line-local.
 */
export const MAXIMUM_SCANNED_LENGTH: number = 4 * 1024 * 1024;

/**
 * Creates a source over a document held as one string, coloured when lines are requested.
 *
 * Text over {@link MAXIMUM_SCANNED_LENGTH} stays plain when its grammar is not line-local.
 *
 * @param content - Text of the document, exactly as read.
 * @param language - Grammar that colours it.
 * @param firstLine - Number of the first line, for an excerpt of a larger file.
 * @returns Source over the text's lines.
 */
export function toTextLineSource(content: string, language: ESyntaxLanguage, firstLine: number = 1): ICodeLineSource {
  // Keeps a `\r` before the newline: it draws as nothing, and the listing stays equal to the file's text.
  const lines: Array<string> = content.split("\n");
  const isLineLocal: boolean = isLineLocalSyntax(language);

  // Filled on the first line request, so a document that is never drawn costs no scan.
  let scanned: Nullable<Array<Array<ISyntaxSpan>>> = null;

  function getSpans(index: number): ReadonlyArray<ISyntaxSpan> {
    const text: string = lines[index];

    if (!text) {
      return EMPTY_ARRAY;
    }

    if (isLineLocal) {
      return highlightSyntax(text, language);
    }

    if (content.length > MAXIMUM_SCANNED_LENGTH) {
      return [{ token: ESyntaxToken.PLAIN, text }];
    }

    scanned ??= toScannedLines(content, lines.length, language);

    return scanned[index];
  }

  return {
    count: lines.length,
    getLine: (index: number): ICodeLine => ({ number: firstLine + index, spans: getSpans(index) }),
    layout: lines,
    indexOfLine: (number: number): number => {
      const at: number = number - firstLine;

      return at >= 0 && at < lines.length ? at : -1;
    },
    widestNumber: firstLine + Math.max(lines.length, 1) - 1,
  };
}

/**
 * Colours a document whose grammar crosses lines and splits the spans by line.
 *
 * @param content - Text of the document.
 * @param count - Number of its lines.
 * @param language - Grammar that colours it.
 * @returns Spans of each line, by position.
 */
function toScannedLines(content: string, count: number, language: ESyntaxLanguage): Array<Array<ISyntaxSpan>> {
  const lines: Array<Array<ISyntaxSpan>> = Array.from({ length: count }, () => []);

  let at: number = 0;

  for (const span of highlightSyntax(content, language)) {
    const parts: Array<string> = span.text.split("\n");

    for (let index: number = 0; index < parts.length; index += 1) {
      // Every part after the first starts a new line.
      if (index > 0) {
        at += 1;
      }

      if (parts[index] && at < count) {
        lines[at].push({ token: span.token, text: parts[index] });
      }
    }
  }

  return lines;
}
