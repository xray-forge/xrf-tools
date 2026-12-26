// Auto-generated rust bindings. Do not edit it manually.

import { XrayRoots } from "#/types/xrf-vfs";

/**
 * Whole dialog: its own elements and every phrase.
 *
 * Repeats the logical path and id it was requested by, so a late response cannot be taken for another dialog.
 */
export type DialogDescriptor = {
  /** Logical path of the declaring file, as the project keys it. */
  logicalPath: string;
  id: string;
  /** Selection priority, negative for a dialog meant to sort last. */
  priority: number | null;
  /** The dialog's own elements, such as preconditions, info conditions and `init_func`, without the phrases. */
  elements: Array<DialogElementDescriptor>;
  /** Language the phrase text was resolved in. */
  language: string | null;
  /**
   * Phrases in document order.
   *
   * Empty for a dialog that builds its phrases from script at runtime, such as `dm_traveler_dialog`.
   */
  phrases: Array<DialogPhraseDescriptor>;
};

/** Child element of a dialog or a phrase, as written. */
export type DialogElementDescriptor = {
  /** Element name as written, such as `give_info`. */
  name: string;
  /** Meaning of the element to the engine. */
  kind: DialogElementKind;
  /** Text content with entity references resolved. */
  value: string;
};

/**
 * Meaning of a dialog or phrase child element to the engine.
 *
 * An element keeps its written name beside its kind, so an unrecognised one survives a rewrite. Mods add their own,
 * such as a `go_back` phrase element the engine does not define.
 */
export enum EDialogElementKind {
  /** Translation key of the line, not the line itself. */
  TEXT = "text",
  /** Script call producing the line at runtime, in place of a translation key. */
  SCRIPT_TEXT = "scriptText",
  /** Script call run when the phrase is selected. */
  ACTION = "action",
  /** Script predicate gating visibility. */
  PRECONDITION = "precondition",
  /** Id of a phrase that may follow this one. */
  NEXT = "next",
  /** Info portion granted. */
  GIVE_INFO = "giveInfo",
  /** Info portion revoked. */
  DISABLE_INFO = "disableInfo",
  /** Info portion required. */
  HAS_INFO = "hasInfo",
  /** Info portion that must be absent. */
  DONT_HAS_INFO = "dontHasInfo",
  /** Flag of a phrase that ends the conversation when selected. */
  IS_FINAL = "isFinal",
  /** Script call run when the dialog is initialised. */
  INIT_FUNC = "initFunc",
  /** Container without a value: `phrase_list` or `phrase`. */
  CONTAINER = "container",
  /** Element outside the schema, kept and reported. */
  UNKNOWN = "unknown",
}

/** Every `EDialogElementKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type DialogElementKind = `${EDialogElementKind}`;

/** Dialog file of a project, keyed by its logical path. */
export type DialogFileDescriptor = {
  /** Host path of a loose file; absent for an archived one. */
  physicalPath: string | null;
  /** Whether an edit can be written back, false for an archived file. */
  isEditable: boolean;
  /** Encoding the file was decoded with, which a rewrite must use. */
  encoding: string;
  dialogs: Array<DialogSummaryDescriptor>;
};

/**
 * Problem found while opening a project, such as an element outside the schema or an unreadable file.
 *
 * Opening continues past it, and does not validate the project otherwise.
 */
export type DialogFinding = {
  rule: string;
  subject: string | null;
  message: string;
};

/** Phrase of a dialog, with its line resolved. */
export type DialogPhraseDescriptor = {
  /** Id within the dialog, referenced by `next`; the entry phrase is `0`. */
  id: string;
  /** Translation key of the line, absent when a `script_text` call builds the line. */
  textKey: string | null;
  /** Line in the language the dialog was described for. */
  text: string | null;
  /** Whether selecting this phrase ends the conversation. */
  isFinal: boolean;
  /** Whether a `phrase_list` holds the phrase, and not its dialog directly; an insertion must use the same form. */
  isInPhraseList: boolean;
  /** Ids of the phrases that may follow, in the order the player sees them. */
  next: Array<string>;
  /** Every child element in document order, including those the other fields hold. */
  elements: Array<DialogElementDescriptor>;
};

/**
 * Index of an opened dialog project.
 *
 * Holds the prefixes it was read from, because the mode and any overrides decide them and a later read must use the
 * same ones.
 */
export type DialogProjectDescriptor = {
  mode: DialogProjectMode;
  /** Roots the project was opened over. */
  roots: XrayRoots;
  /** Logical prefix the dialogs were read from. */
  dialogsPrefix: string;
  /** Logical prefix dialog text is read from. */
  translationsPrefix: string;
  /** Whether every file is loose, so an edit of any can be saved. */
  isEditable: boolean;
  /** Languages the text tree offers. */
  languages: Array<string>;
  /** Number of distinct translation keys in the text tree. */
  textKeys: number;
  /** Files by logical path, in logical-path order. */
  files: { [key in string]: DialogFileDescriptor };
  findings: Array<DialogFinding>;
};

/**
 * Layout a dialog project is read with, which decides only where the text sits.
 *
 * Both layouts keep the dialogs under one logical prefix. The default is `Gamedata`, unlike `TranslationProjectMode`,
 * because dialog tools mostly read shipped game data.
 */
export enum EDialogProjectMode {
  /** Shipped gamedata, with text in `configs\text\<language>`. */
  GAMEDATA = "gamedata",
  /** XRF sources, with text in `translations`, as JSON files carrying every language. */
  SOURCE = "source",
}

/** Every `EDialogProjectMode` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type DialogProjectMode = `${EDialogProjectMode}`;

/** Entry of the project index for one dialog; [`DialogDescriptor`](crate::DialogDescriptor) holds the whole dialog. */
export type DialogSummaryDescriptor = {
  id: string;
  phrases: number;
  priority: number | null;
};
