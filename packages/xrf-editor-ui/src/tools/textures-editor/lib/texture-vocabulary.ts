import { TextureVocabularyEntry } from "@xrf/ipc/types/xrf-editor-textures";

/**
 * Lists the values to offer for a descriptor field.
 *
 * A stored number the SDK does not name is appended, so it stays visible and is saved back unchanged. A newer converter
 * or a hand edit can store one.
 *
 * @param entries - Named values of the field, from the backend's vocabulary.
 * @param value - Number the descriptor stores.
 * @returns The named values, with at most one more for the stored number.
 */
export function toVocabularyOptions(
  entries: ReadonlyArray<TextureVocabularyEntry>,
  value: number
): ReadonlyArray<TextureVocabularyEntry> {
  return entries.some((entry: TextureVocabularyEntry) => entry.value === value)
    ? entries
    : [...entries, { label: `Unknown (${value})`, value }];
}
