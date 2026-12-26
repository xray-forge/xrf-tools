import {
  ELtxResolvedFieldOrigin,
  LtxResolvedField,
  LtxResolvedFieldOrigin,
  LtxResolvedIndexEntry,
  LtxResolvedSection,
} from "@xrf/ipc/types/xrf-ltx-inspect";
import { ESyntaxToken, ISyntaxSpan } from "@xrf/syntax";
import { assertExhaustive, Nullable } from "@xrf/types";
import { ICodeLine, ICodeLineSource } from "@xrf/ui/code/lines";

/**
 * Name of the unnamed section, which holds the fields written before the first header.
 */
export const ROOT_SECTION: string = "";

/**
 * Label of the unnamed section where a name is expected.
 */
export const ROOT_SECTION_LABEL: string = "(written before any section header)";

/**
 * Section and the lines it takes in the resolved document, including the blank line after its fields.
 */
interface IResolvedPlacement {
  entry: LtxResolvedIndexEntry;
  /** Line of the header, from one. */
  firstLine: number;
  /** Blank line after the fields. */
  lastLine: number;
}

/**
 * Layout of a resolved document: the lines each section takes.
 *
 * It depends on the index alone and is built once per resolution. A landed page of bodies makes a new source over the
 * same layout.
 */
export interface IResolvedLayout {
  /** Number of lines in the document. */
  lineCount: number;
  /**
   * Creates a line source that fills the layout with the bodies read so far.
   *
   * @param bodies - Section bodies by name; the fields of a missing one show as blank lines.
   * @returns Source that builds a line only when it is read.
   */
  toSource(bodies?: Nullable<ReadonlyMap<string, LtxResolvedSection>>): ICodeLineSource;
  /**
   * Lists the sections with any line in a range, both ends included, in index order.
   *
   * A section scrolled partly out of the range is listed too, since some of its fields are visible.
   */
  getSectionsInRange(firstLine: number, lastLine: number): Array<string>;
  /**
   * Returns the line of a section's header, or null when the document does not hold the section.
   */
  getSectionLine(name: string): Nullable<number>;
}

/**
 * Lays out a resolution from its index, without building any line.
 *
 * Field counts give every section its height before its body is read, so a page that lands later changes text and never
 * moves a line. A real `system.ltx` resolves to 551,000 lines, so `toSource` builds only those the listing reads.
 *
 * Lines are numbered from one, so a number is always the line's position plus one.
 *
 * @param sections - Sections to show, already narrowed, in the dialect's output order.
 * @returns Layout of those sections.
 */
export function toResolvedLayout(sections: ReadonlyArray<LtxResolvedIndexEntry>): IResolvedLayout {
  const placements: Array<IResolvedPlacement> = [];
  const sectionLines: Map<string, number> = new Map();

  let number: number = 1;

  for (const entry of sections) {
    const firstLine: number = number;

    // A header, one line per field, and a blank line.
    number += entry.fieldCount + 2;

    placements.push({ entry, firstLine, lastLine: number - 1 });

    // Names are unique in a valid resolution. For a malformed one the first section wins, so a jump lands on it.
    if (!sectionLines.has(entry.name)) {
      sectionLines.set(entry.name, firstLine);
    }
  }

  const lineCount: number = number - 1;

  return {
    getSectionLine: (name: string): Nullable<number> => sectionLines.get(name) ?? null,
    getSectionsInRange: (firstLine: number, lastLine: number): Array<string> =>
      selectPlacements(placements, firstLine, lastLine),
    lineCount,
    toSource: (bodies?: Nullable<ReadonlyMap<string, LtxResolvedSection>>): ICodeLineSource => ({
      count: lineCount,
      getLine: (index: number): ICodeLine => toLine(placements, bodies, index),
      // Shared by every source of this layout, which marks them as one document.
      layout: placements,
      indexOfLine: (line: number): number => (line >= 1 && line <= lineCount ? line - 1 : -1),
      widestNumber: lineCount,
    }),
  };
}

/**
 * Builds the line at one position: a header, a field or the blank line after a section.
 *
 * A field whose body is not read yet is blank, so nothing moves when it lands.
 *
 * @param placements - Sections of the document, in line order.
 * @param bodies - Bodies read so far, by section name.
 * @param index - Position in the document, from zero.
 * @returns The line, blank when the position is outside the document.
 */
function toLine(
  placements: ReadonlyArray<IResolvedPlacement>,
  bodies: Nullable<ReadonlyMap<string, LtxResolvedSection>> | undefined,
  index: number
): ICodeLine {
  const number: number = index + 1;
  const placement: Nullable<IResolvedPlacement> = placements[findPlacement(placements, number)] ?? null;

  // The listing can ask for a line past the end while a shorter document replaces a taller one.
  if (!placement || number < placement.firstLine) {
    return { number, spans: [] };
  }

  const entry: LtxResolvedIndexEntry = placement.entry;
  const offset: number = number - placement.firstLine;

  if (offset === 0) {
    return { number, spans: toHeaderSpans(entry) };
  }

  if (offset > entry.fieldCount) {
    return { number, spans: [] };
  }

  const field: Nullable<LtxResolvedField> = bodies?.get(entry.name)?.fields[offset - 1] ?? null;

  return { number, spans: field ? toFieldSpans(field, entry.name === ROOT_SECTION) : [] };
}

/**
 * Describes the origin of a resolved field's value, in the words `ltx inspect` uses.
 *
 * @param origin - Recorded origin of the field.
 * @param isRootSection - Whether the field belongs to the unnamed section, whose recorded file is not exact.
 * @returns One line without final punctuation.
 */
export function describeResolvedFieldOrigin(origin: LtxResolvedFieldOrigin, isRootSection: boolean = false): string {
  switch (origin.kind) {
    case ELtxResolvedFieldOrigin.DECLARED:
      // The unnamed section merges across configs, so its recorded file is the first one merged, not the one that
      // writes the field.
      return origin.file && !isRootSection ? `written here, in ${origin.file}` : "written here";

    case ELtxResolvedFieldOrigin.INHERITED:
      return origin.file
        ? `inherited from [${origin.section}] in ${origin.file}`
        : `inherited from [${origin.section}]`;

    case ELtxResolvedFieldOrigin.LOADED:
      return origin.operation
        ? `set by ${origin.file} ('${origin.operation}', depth ${origin.depth})`
        : `set by ${origin.file} (depth ${origin.depth})`;

    case ELtxResolvedFieldOrigin.UNRECORDED:
      // The resolution was made without origins, so none is claimed.
      return "origin not recorded";

    default:
      return assertExhaustive(origin);
  }
}

/**
 * Returns the spans of a section header.
 *
 * Every parent gets the same colour; only the authored view shows whether one resolves.
 */
function toHeaderSpans(entry: LtxResolvedIndexEntry): Array<ISyntaxSpan> {
  if (entry.name === ROOT_SECTION) {
    // No file writes `[]`, so the line describes the fields under it instead.
    return [{ text: "; fields written before any section header", token: ESyntaxToken.COMMENT }];
  }

  const spans: Array<ISyntaxSpan> = [{ text: `[${entry.name}]`, token: ESyntaxToken.SECTION }];

  entry.parents.forEach((parent: string, at: number) => {
    spans.push({ text: at === 0 ? ":" : ",", token: ESyntaxToken.OPERATOR });
    spans.push({ text: parent, token: ESyntaxToken.TYPE });
  });

  return spans;
}

/**
 * Returns the spans of a resolved field, followed by the origin of its value.
 *
 * The value stays plain: its comment is already stripped, so a `;` in it is data, which the LTX rules would grey out.
 * The origin follows a `;`, so a copied line is still valid LTX.
 */
function toFieldSpans(field: LtxResolvedField, isRootSection: boolean): Array<ISyntaxSpan> {
  return [
    { text: field.key, token: ESyntaxToken.KEY },
    { text: " ", token: ESyntaxToken.PLAIN },
    { text: "=", token: ESyntaxToken.OPERATOR },
    { text: ` ${field.value}`, token: ESyntaxToken.PLAIN },
    { text: `  ; ${describeResolvedFieldOrigin(field.origin, isRootSection)}`, token: ESyntaxToken.COMMENT },
  ];
}

/**
 * Finds the section holding a line by binary search, since it runs for every drawn line and every scroll.
 *
 * @param placements - Sections in ascending line order, without gaps.
 * @param line - Line number to find.
 * @returns Index of the section, or `placements.length` when the line is past the last one.
 */
function findPlacement(placements: ReadonlyArray<IResolvedPlacement>, line: number): number {
  let low: number = 0;
  let high: number = placements.length;

  while (low < high) {
    const middle: number = (low + high) >>> 1;

    if (placements[middle].lastLine < line) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low;
}

/**
 * Lists the names of the sections overlapping a range of lines, both ends included.
 */
function selectPlacements(
  placements: ReadonlyArray<IResolvedPlacement>,
  firstLine: number,
  lastLine: number
): Array<string> {
  if (lastLine < firstLine) {
    return [];
  }

  const low: number = findPlacement(placements, firstLine);
  const names: Array<string> = [];

  for (let at: number = low; at < placements.length && placements[at].firstLine <= lastLine; at += 1) {
    names.push(placements[at].entry.name);
  }

  return names;
}
