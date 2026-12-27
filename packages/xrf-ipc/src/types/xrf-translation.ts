// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome } from "#/types/xrf-job";
import { Report } from "#/types/xrf-report";
import { XrayRoots } from "#/types/xrf-vfs";

/** Totals of one language's build. */
export type TranslationBuildLanguageSummary = {
  language: string;
  /** String tables written for this language, one per source. */
  files: number;
  /** Entries written to the tables, with an id counted once per file and untranslated ids included. */
  entries: number;
};

/** Totals of a build over every language. */
export type TranslationBuildResult = {
  /** Whether the run compiled every source or was cancelled between them. */
  outcome: JobOutcome;
  duration: number;
  /** Sources read. */
  sources: number;
  /** String tables written, over every language. */
  files: number;
  /** Totals per language, in build order. */
  languages: Array<TranslationBuildLanguageSummary>;
};

/** Every `kind` the `TranslationEdit` union is told apart by, so a switch or a comparison names one. */
export enum ETranslationEdit {
  /** Replaces the entry's value, the last one when the id repeats, or appends the entry. */
  SET = "set",
  /** Removes the entry with all its duplicates. */
  REMOVE = "remove",
}

/**
 * Change to one translation entry, in either file format.
 *
 * The value is a [`TranslationVariant`], so an edit can keep the array of lines a JSON source may hold.
 */
export type TranslationEdit =
  /** Replaces the entry's value, the last one when the id repeats, or appends the entry. */
  | { kind: "set"; id: string; value: TranslationVariant }
  /** Removes the entry with all its duplicates. */
  | { kind: "remove"; id: string };

/** Translation file, with the source of each language's copy. */
export type TranslationFile = {
  /**
   * Source of each language; every language of a JSON file has the same one.
   *
   * Editability differs by language, since one may come from a `.db` volume and the next from disk.
   */
  sources: { [key in string]: TranslationSource };
  entries: { [key in string]: { [key in string]: TranslationVariant | null } };
};

/** Problem in a translations root that was opened anyway. */
export type TranslationFinding = {
  rule: string;
  subject: string | null;
  message: string;
};

/**
 * Outcome of one format run or check.
 *
 * The fields match those of `LtxProjectFormatResult`, so both `format --check` commands report one shape.
 */
export type TranslationFormatResult = {
  /** Whether the run reached the last file or was cancelled between files. */
  outcome: JobOutcome;
  /** Time since the caller created the job handle. */
  duration: number;
  /** Part of `duration` that passed before the first file. */
  startupDuration: number;
  /** Sources that were not canonical, rewritten by a run and reported by a check. */
  invalidFiles: number;
  /** Paths of the sources counted by `invalid_files`, in selection order. */
  toFormat: Array<string>;
  totalFiles: number;
  validFiles: number;
};

/** Language of a translation, serialized as its code; `all` means every language. */
export enum ETranslationLanguage {
  ALL = "all",
  ENGLISH = "eng",
  RUSSIAN = "rus",
  UKRAINIAN = "ukr",
  POLISH = "pol",
  FRENCH = "fra",
  GERMAN = "ger",
  ITALIAN = "ita",
  SPANISH = "spa",
}

/** Every `ETranslationLanguage` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TranslationLanguage = `${ETranslationLanguage}`;

/** Outcome of one import run: counts of what changed, and findings on single files. */
export type TranslationParseResult = {
  /** Whether the run read every table or was cancelled between them. */
  outcome: JobOutcome;
  duration: number;
  /** Language of every entry read. */
  language: string;
  /** Whether the run wrote nothing. */
  isDryRun: boolean;
  stats: TranslationParseStats;
  /** Findings of the run as a report. */
  report: Report;
};

/** Counts of one import run. */
export type TranslationParseStats = {
  /** String tables read. */
  filesRead: number;
  /** JSON sources created. */
  filesCreated: number;
  /** JSON sources the merge changed. */
  filesUpdated: number;
  /** JSON sources the merge did not change. */
  filesUnchanged: number;
  /**
   * Files not imported, because they are unreadable, are not string tables, hold no entries, or their existing source
   * cannot be read.
   */
  filesSkipped: number;
  /** Entries read from the XML, before merging. */
  entriesRead: number;
  /** Ids that had neither text nor `null` in this language. */
  entriesInserted: number;
  /** `null` entries replaced with text. */
  entriesFilled: number;
  /** Ids whose text already matched. */
  entriesUnchanged: number;
  /** Ids whose existing text differed, kept unless the run overwrites. */
  entriesConflicted: number;
  /** `null` entries added for languages a file carries and a record lacked. */
  placeholdersAdded: number;
};

/** Opened translations root in either layout. */
export type TranslationProjectDescriptor = {
  mode: TranslationProjectMode;
  /** Roots the project was opened over. */
  roots: XrayRoots;
  /** Logical prefix the string tables were read from. */
  prefix: string;
  /** Languages of the root, in discovery order. */
  languages: Array<string>;
  /**
   * Code page each language is written in, which limits its characters.
   *
   * A language XRF builds has the code page the game draws it with; another has the one its own files declare.
   */
  encodings: { [key in string]: string };
  /** Whether every file is loose, so all edits can be saved. A source without a physical path is the read-only one. */
  isEditable: boolean;
  /** Files by the logical name the layout groups them under. */
  files: { [key in string]: TranslationFile };
  findings: Array<TranslationFinding>;
};

/** Layout of a translations root. */
export enum ETranslationProjectMode {
  /** XRF sources: multi-language JSON files, one per string table. */
  SOURCE = "source",
  /** Shipped gamedata: `text\<language>\*.xml`, where the directory carries the language. */
  GAMEDATA = "gamedata",
}

/** Every `ETranslationProjectMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type TranslationProjectMode = `${ETranslationProjectMode}`;

/**
 * Place of one language's copy of a file: its logical path, and its physical path when the file is loose.
 *
 * An archived copy has no physical path and cannot be edited, since the bytes of a `.db` volume are not edited in
 * place.
 *
 * The physical path is only for display. Its portable form loses names that are not Unicode, and any `\` a host allows
 * in a name. A save uses the logical path (`TranslationEditor::render_edits`) and commits through the VFS.
 */
export type TranslationSource = {
  logicalPath: string;
  physicalPath: string | null;
};

/** Text of one translation: a single line, or several lines joined on build. */
export type TranslationVariant = string | Array<string>;

/** Completeness of one language in one file. */
export type TranslationVerifyLanguageSummary = {
  /** Path of the source, as the project addresses it. */
  file: string;
  language: string;
  /** Ids in the file, equal for all its languages. */
  checked: number;
  /** Ids without text in this language, an explicit `null` included. */
  missing: number;
};

/** Outcome of a verification: the completeness of each file by language, and what the game would refuse or show wrong. */
export type TranslationVerifyResult = {
  /** Whether the run checked every source or was cancelled between them. */
  outcome: JobOutcome;
  duration: number;
  checkedTranslationsCount: number;
  missingTranslationsCount: number;
  /** Completeness per file and language, in discovery order. */
  languages: Array<TranslationVerifyLanguageSummary>;
  /**
   * Problems the game would refuse or show wrong: a character outside a language's code page, a line too long for its
   * XML reader, an id two sources define, and two sources that build to one table.
   */
  engineFindings: Array<TranslationFinding>;
};
