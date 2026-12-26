import { EMPTY_ARRAY } from "@xrf/collections";
import { LtxFileStructure, LtxStructureInclude, LtxStructureSection } from "@xrf/ipc/types/xrf-ltx-inspect";
import { ESyntaxToken, ISyntaxSpan } from "@xrf/syntax";
import { Maybe, Nullable } from "@xrf/types";
import { ECodeLineMark, ICodeLine, ICodeLineSource } from "@xrf/ui/code/lines";

import { toLexicalLine } from "@/tools/configs-explorer/lib/lexical";

/**
 * Creates a line source of a config from its text and structure.
 *
 * @param text - Lines of the config; index `n` holds line `n + 1`.
 * @param structure - Structure of the same file, or null when it was not read.
 * @param marks - Gutter marks by line, built from findings.
 * @returns Source whose lines are numbered from one.
 */
export function toDocumentLineSource(
  text: ReadonlyArray<string>,
  structure: Nullable<LtxFileStructure>,
  marks: ReadonlyMap<number, ECodeLineMark> = new Map()
): ICodeLineSource {
  const sections: ReadonlyMap<number, LtxStructureSection> = new Map(
    (structure?.sections ?? []).map((section: LtxStructureSection) => [section.line, section])
  );
  // An include wins over a section on the same line.
  const includes: ReadonlyMap<number, LtxStructureInclude> = new Map(
    (structure?.includes ?? []).map((include: LtxStructureInclude) => [include.line, include])
  );

  function getSpans(number: number): ReadonlyArray<ISyntaxSpan> {
    const line: string = text[number - 1];
    const include: Maybe<LtxStructureInclude> = includes.get(number);

    if (include) {
      return toIncludeSpans(include, line ?? "");
    }

    const section: Maybe<LtxStructureSection> = sections.get(number);

    if (section) {
      return toSectionSpans(section, line ?? "");
    }

    // Shared, because many lines of a config are blank and each would allocate an array.
    return line ? toLexicalLine(line) : EMPTY_ARRAY;
  }

  return {
    count: text.length,
    getLine: (index: number): ICodeLine => ({
      mark: marks.get(index + 1),
      number: index + 1,
      spans: getSpans(index + 1),
    }),
    // The text identifies the document: new marks keep it, another config replaces it.
    layout: text,
    indexOfLine: (number: number): number => (number >= 1 && number <= text.length ? number - 1 : -1),
    widestNumber: Math.max(text.length, 1),
  };
}

/**
 * Returns the spans of a section header, its parents coloured by whether they resolve.
 */
function toSectionSpans(section: LtxStructureSection, line: string): Array<ISyntaxSpan> {
  const bracketed: string = `${section.operation}[${section.name}]`;
  const at: number = line.indexOf(bracketed);

  if (at === -1) {
    return [{ token: ESyntaxToken.SECTION, text: line }];
  }

  const spans: Array<ISyntaxSpan> = [];

  if (at > 0) {
    spans.push({ token: ESyntaxToken.PLAIN, text: line.slice(0, at) });
  }

  spans.push({ token: ESyntaxToken.SECTION, text: bracketed });

  const rest: string = line.slice(at + bracketed.length);

  if (!rest) {
    return spans;
  }

  // The rest holds the parents and any comment; the text between two parents is an operator.
  let cursor: number = 0;

  for (const parent of section.parents) {
    const found: number = rest.indexOf(parent.name, cursor);

    if (found === -1) {
      continue;
    }

    if (found > cursor) {
      spans.push({ token: ESyntaxToken.OPERATOR, text: rest.slice(cursor, found) });
    }

    spans.push({ token: parent.resolves ? ESyntaxToken.TYPE : ESyntaxToken.PLAIN, text: parent.name });
    cursor = found + parent.name.length;
  }

  if (cursor < rest.length) {
    spans.push({ token: ESyntaxToken.PLAIN, text: rest.slice(cursor) });
  }

  return spans;
}

/**
 * Returns the span of an include, coloured by whether it reaches any file.
 */
function toIncludeSpans(include: LtxStructureInclude, line: string): Array<ISyntaxSpan> {
  return [
    {
      token: include.resolved.length ? ESyntaxToken.DIRECTIVE : ESyntaxToken.PLAIN,
      text: line,
    },
  ];
}
