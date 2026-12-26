// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  TranslationSaveOutcome,
  TranslationsBuildRequest,
  TranslationsFormatRequest,
  TranslationsOpenRequest,
  TranslationsParseRequest,
  TranslationsVerifyRequest,
} from "#/types/xrf-editor-translations";
import { JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import {
  TranslationBuildResult,
  TranslationEdit,
  TranslationFormatResult,
  TranslationParseResult,
  TranslationProjectDescriptor,
  TranslationProjectMode,
  TranslationVerifyResult,
} from "#/types/xrf-translation";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `translations` plugin. */
export enum ETranslationsCommand {
  BUILD_PROJECT = "plugin:translations|build_project",
  CHECK_PROJECT_FORMAT = "plugin:translations|check_project_format",
  CLOSE_PROJECT = "plugin:translations|close_project",
  DETECT_MODE = "plugin:translations|detect_mode",
  FORMAT_PROJECT = "plugin:translations|format_project",
  OPEN_PROJECT = "plugin:translations|open_project",
  PARSE_PROJECT = "plugin:translations|parse_project",
  RESTORE_PROJECT = "plugin:translations|restore_project",
  SAVE = "plugin:translations|save",
  VALIDATE_TEXT = "plugin:translations|validate_text",
  VERIFY_PROJECT = "plugin:translations|verify_project",
}

/** Commands */
export const translationsCommands = {
  /** Compiles translation sources into string tables per language; only one build runs at a time. */
  buildProject: (request: TranslationsBuildRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TranslationBuildResult>(ETranslationsCommand.BUILD_PROJECT, { request, jobId, progress }),
  /**
   * Reports which JSON translation sources of a directory are not normalized.
   *
   * It never runs beside a format, so it reads no half-written file.
   */
  checkProjectFormat: (request: TranslationsFormatRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TranslationFormatResult>(ETranslationsCommand.CHECK_PROJECT_FORMAT, { request, jobId, progress }),
  /** Closes the translation projects of `session_ids`, open or still opening; a closed one refuses reads and saves. */
  closeProject: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ETranslationsCommand.CLOSE_PROJECT, { sessionIds }),
  /** Returns the project layout the roots look like, for the open form to preselect; they are searched on the pool. */
  detectMode: (roots: XrayRoots) => __TAURI_INVOKE<TranslationProjectMode>(ETranslationsCommand.DETECT_MODE, { roots }),
  /** Normalizes the JSON translation sources of a directory; refused while an open project overlaps the directory. */
  formatProject: (request: TranslationsFormatRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TranslationFormatResult>(ETranslationsCommand.FORMAT_PROJECT, { request, jobId, progress }),
  /**
   * Opens a translation project through the shared roots, reading it on the pool.
   *
   * A commit that changes a file the project read makes it read again.
   */
  openProject: (request: TranslationsOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<TranslationProjectDescriptor>>(ETranslationsCommand.OPEN_PROJECT, { request }),
  /** Imports one language's XML string tables into JSON sources; only one import runs at a time. */
  parseProject: (request: TranslationsParseRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TranslationParseResult>(ETranslationsCommand.PARSE_PROJECT, { request, jobId, progress }),
  /** Returns the newest translation project `tool` opened in the calling window, for a page that reloaded. */
  restoreProject: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<TranslationProjectDescriptor>>(ETranslationsCommand.RESTORE_PROJECT, { tool }),
  /** Saves the pending edits of the project `session_id`, keyed by file and then language: every file or none. */
  save: (sessionId: SessionId, edits: { [key in string]: { [key in string]: Array<TranslationEdit> } }) =>
    __TAURI_INVOKE<TranslationSaveOutcome>(ETranslationsCommand.SAVE, { sessionId, edits }),
  /**
   * Returns why a language cannot hold a value, or null when it can.
   *
   * A character may be missing from the language's code page, or the text may be too long for the game to load.
   */
  validateText: (sessionId: SessionId, language: string, text: string) =>
    __TAURI_INVOKE<string | null>(ETranslationsCommand.VALIDATE_TEXT, { sessionId, language, text }),
  /** Reports missing translations per language, and texts the game would refuse or show wrong. */
  verifyProject: (request: TranslationsVerifyRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<TranslationVerifyResult>(ETranslationsCommand.VERIFY_PROJECT, { request, jobId, progress }),
};

/** What each command of the `translations` plugin takes and resolves to, keyed by its wire name. */
export interface ITranslationsCommandSignatures {
  [ETranslationsCommand.BUILD_PROJECT]: IIpcCommandSignature<
    typeof translationsCommands.buildProject,
    ["request", "jobId", "progress"]
  >;
  [ETranslationsCommand.CHECK_PROJECT_FORMAT]: IIpcCommandSignature<
    typeof translationsCommands.checkProjectFormat,
    ["request", "jobId", "progress"]
  >;
  [ETranslationsCommand.CLOSE_PROJECT]: IIpcCommandSignature<typeof translationsCommands.closeProject, ["sessionIds"]>;
  [ETranslationsCommand.DETECT_MODE]: IIpcCommandSignature<typeof translationsCommands.detectMode, ["roots"]>;
  [ETranslationsCommand.FORMAT_PROJECT]: IIpcCommandSignature<
    typeof translationsCommands.formatProject,
    ["request", "jobId", "progress"]
  >;
  [ETranslationsCommand.OPEN_PROJECT]: IIpcCommandSignature<typeof translationsCommands.openProject, ["request"]>;
  [ETranslationsCommand.PARSE_PROJECT]: IIpcCommandSignature<
    typeof translationsCommands.parseProject,
    ["request", "jobId", "progress"]
  >;
  [ETranslationsCommand.RESTORE_PROJECT]: IIpcCommandSignature<typeof translationsCommands.restoreProject, ["tool"]>;
  [ETranslationsCommand.SAVE]: IIpcCommandSignature<typeof translationsCommands.save, ["sessionId", "edits"]>;
  [ETranslationsCommand.VALIDATE_TEXT]: IIpcCommandSignature<
    typeof translationsCommands.validateText,
    ["sessionId", "language", "text"]
  >;
  [ETranslationsCommand.VERIFY_PROJECT]: IIpcCommandSignature<
    typeof translationsCommands.verifyProject,
    ["request", "jobId", "progress"]
  >;
}
