import type { ISearchRecord } from "#/search/search-record";

/**
 * Start and end of every name's token. No word of the site starts so, and Pagefind also finds the words that a query
 * only starts, so a token needs an end.
 */
const TOKEN_MARK: string = "xqz";

/**
 * Returns the tokens of the names an entry is found by first: its own, and its own after each heading above it.
 */
export function getNameTokens({ parents, title }: Pick<ISearchRecord, "parents" | "title">): Array<string> {
  const names: Array<string> = getNames(title);
  const longNames: Array<string> = parents.flatMap((parent) => names.map((name) => `${parent} ${name}`));

  return [...new Set([...names, ...longNames].map(toNameToken))];
}

/**
 * Joins a name into the one word that stands for it in the index, or an empty text for a name without letters.
 *
 * Pagefind matches words in any order and among others, so only a word of its own finds an exact name. Case, spaces and
 * punctuation do not count: `view.shadows` is also `View shadows`.
 */
export function toNameToken(name: string): string {
  const letters: string = name.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

  return letters && `${TOKEN_MARK}${letters}${TOKEN_MARK}`;
}

/**
 * Returns the names a title states: `-d, --dest <dest>` is `-d` and `--dest`.
 */
function getNames(title: string): Array<string> {
  // An option's name ends where the placeholder of its value starts.
  return [title, ...title.split(",").map((name) => name.replace(/(\S)[\s=]*[<[].*$/, "$1"))];
}
