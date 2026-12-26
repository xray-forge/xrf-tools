/**
 * Cell of a translations project: the text of one entry in one language of one file.
 */
export interface ITranslationCell {
  /** Logical file name, as the project lists it. */
  file: string;
  language: string;
  /** Id of the entry. */
  id: string;
}

/**
 * Separator of a cell key's parts; `\0` occurs in no logical path, language tag or translation id.
 */
const SEPARATOR: string = "\0";

/**
 * Returns the key of a cell, which `parseTranslationCellKey` reads back.
 */
export function toTranslationCellKey(cell: ITranslationCell): string {
  return [cell.file, cell.language, cell.id].join(SEPARATOR);
}

/**
 * Returns the cell named by a key that `toTranslationCellKey` made.
 */
export function parseTranslationCellKey(key: string): ITranslationCell {
  const [file = "", language = "", id = ""] = key.split(SEPARATOR);

  return { file, language, id };
}
