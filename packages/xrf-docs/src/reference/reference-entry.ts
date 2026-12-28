import { groupBy } from "#/reference/group-by";
import { formatLink, formatProse, formatTable, formatWords } from "#/reference/reference-text";

/**
 * Word that an entry takes.
 */
export interface IReferenceWord {
  name: string;
  /** Meaning of the word as help text, when its program states it. */
  about?: string | null;
}

/**
 * Entry of a page for one setting, option, argument or field, with an address of its own. Its texts are Markdown.
 */
export interface IReferenceEntry {
  /** Name as a line or a file writes it, which the heading shows as code. */
  name: string;
  /** Address of the entry on its page. */
  id: string;
  isRequired?: boolean;
  /** Value used when it is left out. */
  default?: string | null;
  /** Values it takes. */
  takes?: string;
  /** Whether `words` lists everything it takes. */
  isListed?: boolean;
  /** Sentence that follows what it takes. */
  note?: string;
  about?: string;
  words?: ReadonlyArray<IReferenceWord>;
}

/**
 * Fewest entries that need an index.
 */
const LEAST_INDEXED: number = 8;

/**
 * Writes an entry under a heading of the given level.
 */
export function writeEntry(entry: IReferenceEntry, level: number): string {
  const facts: Array<string> = [
    entry.isRequired ? "Required." : "",
    entry.default ? `Default: ${entry.default}.` : "",
    entry.takes && !entry.isListed ? `Takes: ${entry.takes}.` : "",
    entry.note ?? "",
  ];

  return [
    `\n${"#".repeat(level)} \`${entry.name}\` {#${entry.id}}\n`,
    ...[facts.filter(Boolean).join(" "), entry.about].filter(Boolean).map((text) => `\n${text}\n`),
    writeWords(entry.words ?? []),
  ].join("");
}

/**
 * Writes entries under a heading of the given level, or nothing when there are none.
 */
export function writeEntries(title: string, entries: ReadonlyArray<IReferenceEntry>, level: number): string {
  return entries.length
    ? `\n${"#".repeat(level)} ${title}\n${entries.map((entry) => writeEntry(entry, level + 1)).join("")}`
    : "";
}

/**
 * Writes the table that opens a long page, with a link to each entry, or nothing for a page short enough without one.
 */
export function writeEntryIndex(title: string, entries: ReadonlyArray<IReferenceEntry>): string {
  if (entries.length < LEAST_INDEXED) {
    return "";
  }

  const rows: Array<Array<string>> = entries.map((entry) => [
    formatLink(entry.name, `#${entry.id}`),
    entry.isRequired ? "required" : (entry.default ?? ""),
    entry.takes ?? "",
  ]);

  return `\n${formatTable([title, "Default", "Takes"], rows)}`;
}

/**
 * Lists words with their meanings, those of one meaning together.
 */
function writeWords(words: ReadonlyArray<IReferenceWord>): string {
  if (!words.length) {
    return "";
  }

  const lines: Array<string> = [...groupBy(words, ({ about, name }) => about || name).values()].map((same) => {
    const [{ about }] = same;

    return `- ${formatWords(same.map(({ name }) => name))}${about ? `: ${formatProse(about)}` : ""}\n`;
  });

  return `\nValues:\n\n${lines.join("")}`;
}
