/** One cell of a translations project: the text of one entry in one language of one file. */
export interface ITranslationCell {
  /** Logical file name, as the project keys it. */
  file: string;
  language: string;
  /** The entry's id. */
  id: string;
}

/** Joins a cell's names into one key; `\0` occurs in no logical path, language tag or translation id. */
const SEPARATOR: string = "\0";

/**
 * @param cell - A cell.
 * @returns Its key as one string, which `parseTranslationCellKey` reads back.
 */
export function toTranslationCellKey(cell: ITranslationCell): string {
  return [cell.file, cell.language, cell.id].join(SEPARATOR);
}

/**
 * @param key - A key `toTranslationCellKey` made.
 * @returns The cell it names.
 */
export function parseTranslationCellKey(key: string): ITranslationCell {
  const [file = "", language = "", id = ""] = key.split(SEPARATOR);

  return { file, language, id };
}
