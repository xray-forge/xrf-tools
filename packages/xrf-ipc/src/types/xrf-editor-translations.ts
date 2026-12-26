// Auto-generated rust bindings. Do not edit it manually.

import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { TranslationLanguage, TranslationProjectDescriptor, TranslationProjectMode } from "#/types/xrf-translation";
import { XrayRoots } from "#/types/xrf-vfs";

/** Compiling translation sources into string tables. */
export const TRANSLATIONS_JOB_BUILD = "translations.build" as const;

/** Checking that translation sources are normalized, writing nothing. */
export const TRANSLATIONS_JOB_CHECK_FORMAT = "translations.check-format" as const;

/** Normalizing translation sources. */
export const TRANSLATIONS_JOB_FORMAT = "translations.format" as const;

/** Importing raw XML string tables into translation sources. */
export const TRANSLATIONS_JOB_PARSE = "translations.parse" as const;

/** Reporting which translations are missing from which languages. */
export const TRANSLATIONS_JOB_VERIFY = "translations.verify" as const;

/** Every `kind` the `TranslationSaveOutcome` union is told apart by, so a switch or a comparison names one. */
export enum ETranslationSaveOutcome {
  /** Edits saved, with the project as it reads now, shared rather than copied. */
  SAVED = "saved",
  /** Edits saved, but the tool closed the project while they were written. */
  STALE = "stale",
}

/** Outcome of a save whose edits are on disk. */
export type TranslationSaveOutcome =
  /** Edits saved, with the project as it reads now, shared rather than copied. */
  | { kind: "saved"; project: SessionSnapshot<TranslationProjectDescriptor> }
  /** Edits saved, but the tool closed the project while they were written. */
  | { kind: "stale" };

/** Request to build string tables. */
export type TranslationsBuildRequest = {
  /** Trees to read the sources from. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
  /** Language to build, or `all`. */
  language: TranslationLanguage;
  /** Host directory the string tables are written to. */
  outputDirectory: string;
  /** Whether entries are sorted within each table. */
  isSorted: boolean;
};

/** Request to format translation sources or check their format. */
export type TranslationsFormatRequest = {
  /** Project directory to format. */
  directory: string;
  /** Line endings to write, or null to keep each file's own. */
  lineEndings: string | null;
};

/** Request to open a translation project under a session id the page chose. */
export type TranslationsOpenRequest = {
  sessionId: SessionId;
  roots: XrayRoots;
  mode: TranslationProjectMode;
  prefix: string | null;
};

/** Request to import XML string tables. */
export type TranslationsParseRequest = {
  /** Trees holding the XML tables, loose or archived. */
  roots: XrayRoots;
  /** Language of every imported entry; `all` is refused. */
  language: TranslationLanguage;
  /** Scope inside those trees, or null to detect it. */
  prefix: string | null;
  /** Directory the JSON sources are written to; existing ones are merged. */
  outputDirectory: string;
  /** File name of the only table to import, or null for every table in the scope. */
  file: string | null;
  /** Whether imported text replaces existing text that differs. */
  isOverwrite: boolean;
  /** Whether to report the changes without writing them. */
  isDryRun: boolean;
};

/** Request to verify translations. */
export type TranslationsVerifyRequest = {
  /** Trees to search, each with its mount mode. */
  roots: XrayRoots;
  /** Scope inside those trees, or null for all of them. */
  prefix: string | null;
  /** Language to check, or `all`. */
  language: TranslationLanguage;
};
