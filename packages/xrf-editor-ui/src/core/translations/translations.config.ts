import { ETranslationLanguage } from "@xrf/ipc/types/xrf-translation";

/**
 * Languages of a translation source, sorted by code, without the all-languages value.
 */
export const TRANSLATION_LANGUAGES: ReadonlyArray<ETranslationLanguage> = Object.values(ETranslationLanguage)
  .filter((language: ETranslationLanguage) => language !== ETranslationLanguage.ALL)
  .sort();

/**
 * Language a form starts with.
 */
export const DEFAULT_TRANSLATION_LANGUAGE: ETranslationLanguage = ETranslationLanguage.ENGLISH;

/**
 * Value that means every language, for commands that accept it.
 */
export const ALL_TRANSLATION_LANGUAGES: ETranslationLanguage = ETranslationLanguage.ALL;

/**
 * Languages offered by commands that can also run for all at once.
 */
export const TRANSLATION_LANGUAGES_WITH_ALL: ReadonlyArray<ETranslationLanguage> = [
  ALL_TRANSLATION_LANGUAGES,
  ...TRANSLATION_LANGUAGES,
];
