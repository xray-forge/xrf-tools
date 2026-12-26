import { ISyntaxSpan } from "@xrf/syntax";
import { Nullable } from "@xrf/types";

/**
 * Severity shown by a gutter mark.
 */
export enum ECodeLineMark {
  ERROR = "error",
  WARNING = "warning",
}

/**
 * Source line of a listing.
 *
 * `number` is shown in the gutter and addresses the line. It is not the position plus one: an excerpt keeps the
 * numbering of its file, and a resolved document is assembled from sections.
 */
export interface ICodeLine {
  number: number;
  spans: ReadonlyArray<ISyntaxSpan>;
  mark?: ECodeLineMark;
}

/**
 * Document of a listing, which builds a line only on request.
 *
 * A resolved document can hold over half a million lines, too many to keep as objects while a screen shows about forty.
 *
 * The line count and positions of a source never change, but `getLine` may answer with new content as pages arrive.
 * Pass a new source with the same `layout` to redraw the listing then.
 */
export interface ICodeLineSource {
  /** Identity of the document; two sources with the same object show the same document. */
  layout: object;
  /** Number of lines in the document. */
  count: number;
  /** Widest number the gutter has to fit. */
  widestNumber: number;
  /**
   * Returns the line at a position.
   *
   * @param index - Position in the document, from zero.
   * @returns The line, possibly a new object on every call.
   */
  getLine(index: number): ICodeLine;
  /**
   * Finds the position of the line that displays a number.
   *
   * @param number - Number shown in the gutter.
   * @returns The position from zero, or -1 when no line displays the number.
   */
  indexOfLine(number: number): number;
}

/**
 * Creates a source over lines already in memory, for documents small enough to hold whole.
 *
 * The number index is built on the first lookup.
 *
 * @param lines - Lines in display order; the array is also the document's identity.
 * @returns Source over the lines.
 */
export function toCodeLineSource(lines: ReadonlyArray<ICodeLine>): ICodeLineSource {
  let indexOfNumber: Nullable<Map<number, number>> = null;
  let widest: number = 1;

  for (const line of lines) {
    if (line.number > widest) {
      widest = line.number;
    }
  }

  return {
    count: lines.length,
    getLine: (index: number): ICodeLine => lines[index],
    layout: lines,
    indexOfLine: (number: number): number => {
      indexOfNumber ??= new Map(lines.map((line: ICodeLine, at: number) => [line.number, at]));

      return indexOfNumber.get(number) ?? -1;
    },
    widestNumber: widest,
  };
}

/**
 * Range of lines on screen, by the numbers they display; both ends are inclusive.
 */
export interface ICodeLineRange {
  firstLine: number;
  lastLine: number;
}
