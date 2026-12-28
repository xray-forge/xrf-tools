/** Characters that can stand before a name. */
const OPENING: RegExp = /^[("']*/;

/** Characters that can stand after a name. */
const CLOSING: RegExp = /[)"'.,;:]*$/;

/** Characters that only a name holds. */
const NAME_MARK: RegExp = /[/\\_*<>$#=]/;

/**
 * Formats a help text as Markdown: each paragraph as sentences, a capital first and a full stop last, its names as code.
 *
 * Help is written for a terminal, so it names files, flags and paths plainly.
 */
export function formatProse(help: string): string {
  return help
    .split("\n\n")
    .map((paragraph) => endSentence(formatNames(paragraph.trim())))
    .join("\n\n");
}

/**
 * Formats the first sentence of a help text, without its full stop.
 */
export function formatSummary(help: string): string {
  return startSentence(formatNames(splitSummary(help)[0].replace(/\.+$/, "")));
}

/**
 * Splits a help text after its first sentence.
 */
export function splitSummary(help: string): [summary: string, details: string] {
  const [summary] = help.split(/(?<=\.)\s+(?=\p{Lu})|\n\n/u, 1);

  return [summary, help.slice(summary.length).trim()];
}

/**
 * Formats words as inline code, with commas between them.
 */
export function formatWords(words: ReadonlyArray<string>): string {
  return words.map((word) => `\`${word}\``).join(", ");
}

/**
 * Joins words as inline code, as in a sentence.
 */
export function joinWords(words: ReadonlyArray<string>): string {
  return words.length > 1 ? `${formatWords(words.slice(0, -1))} and \`${words.at(-1)}\`` : formatWords(words);
}

/**
 * Formats a link that shows a name as code.
 */
export function formatLink(name: string, target: string): string {
  return `[\`${name}\`](${target})`;
}

/**
 * Formats text as a fenced block of code.
 */
export function formatCode(language: string, code: string): string {
  return `\`\`\`${language}\n${code}\n\`\`\``;
}

/**
 * Formats a table, with the delimiters and line breaks in its cells escaped.
 */
export function formatTable(titles: ReadonlyArray<string>, rows: ReadonlyArray<ReadonlyArray<string>>): string {
  return [titles, titles.map(() => "---"), ...rows]
    .map((cells) => `| ${cells.map(escapeCell).join(" | ")} |\n`)
    .join("");
}

function escapeCell(text: string): string {
  return text.replaceAll("|", "\\|").replaceAll("\n", " ");
}

function startSentence(text: string): string {
  return text && `${text[0].toUpperCase()}${text.slice(1)}`;
}

function endSentence(text: string): string {
  return text && `${startSentence(text)}${/[.!?:]$/.test(text) ? "" : "."}`;
}

/**
 * Marks the names in a text as code and escapes the rest, leaving code spans as they are.
 */
function formatNames(text: string): string {
  const segments: Array<string> = text.split("`");

  return segments
    .map((segment, index) =>
      // An unpaired backtick is text, and so is what follows it.
      index % 2 === 1 && index < segments.length - 1 ? segment : segment.split(" ").map(formatWord).join(" ")
    )
    .join("`");
}

function formatWord(word: string): string {
  const opening: string = OPENING.exec(word)?.[0] ?? "";
  let name: string = word.slice(opening.length).replace(CLOSING, "");

  // A function's name keeps its brackets.
  if (name.endsWith("(") && word[opening.length + name.length] === ")") {
    name += ")";
  }

  name = name.replace(/'s$/, "");

  const closing: string = word.slice(opening.length + name.length);

  // A single quoted word is a value to type.
  if (name && opening.endsWith("'") && /^'(?!s)/.test(closing)) {
    return `${opening.slice(0, -1)}\`${name}\`${closing.slice(1)}`;
  }

  return isName(name) ? `${opening}\`${name}\`${closing}` : word.replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}

/**
 * Returns whether a word is a flag, a path, a file name or an extension.
 */
function isName(word: string): boolean {
  // A comparison is no name, and a call with several arguments is several words.
  if (/^[<>=]+$/.test(word) || (word.includes("(") && !word.includes(")"))) {
    return false;
  }

  return /^-+[a-z]/i.test(word) || /\.[a-z]/i.test(word) || NAME_MARK.test(word);
}
