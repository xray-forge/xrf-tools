// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import {
  ConfigsDeclarationSearch,
  ConfigsDocument,
  ConfigsFindDeclarationsRequest,
  ConfigsFormatRequest,
  ConfigsListRequest,
  ConfigsOpenRequest,
  ConfigsProjectDescriptor,
  ConfigsReadDocumentRequest,
  ConfigsReadSectionSchemeRequest,
  ConfigsReadSectionsRequest,
  ConfigsVerifyRequest,
} from "#/types/xrf-editor-configs";
import { SessionRestore } from "#/types/xrf-editor-core";
import { JobProgress } from "#/types/xrf-job";
import {
  LtxAnchoredFinding,
  LtxResolvedIndex,
  LtxResolvedSection,
  LtxSectionSchemeReport,
} from "#/types/xrf-ltx-inspect";
import { LtxProjectFormatResult, LtxProjectVerifyResult } from "#/types/xrf-ltx-project";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";

/** The wire name of every command of the `configs` plugin. */
export enum EConfigsCommand {
  CHECK_DIRECTORY_FORMAT = "plugin:configs|check_directory_format",
  CLOSE_PROJECT = "plugin:configs|close_project",
  FIND_DECLARATIONS = "plugin:configs|find_declarations",
  FORMAT_DIRECTORY = "plugin:configs|format_directory",
  LIST_FINDINGS = "plugin:configs|list_findings",
  LIST_RESOLVED_SECTIONS = "plugin:configs|list_resolved_sections",
  OPEN_PROJECT = "plugin:configs|open_project",
  READ_DOCUMENT = "plugin:configs|read_document",
  READ_RESOLVED_SECTIONS = "plugin:configs|read_resolved_sections",
  READ_SECTION_SCHEME = "plugin:configs|read_section_scheme",
  RESTORE_PROJECT = "plugin:configs|restore_project",
  VERIFY_DIRECTORY = "plugin:configs|verify_directory",
}

/** Commands */
export const configsCommands = {
  /**
   * Reports which LTX configs of the roots are not formatted; never runs beside a format, so it reads no half-written
   * file.
   */
  checkDirectoryFormat: (request: ConfigsFormatRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<LtxProjectFormatResult>(EConfigsCommand.CHECK_DIRECTORY_FORMAT, { request, jobId, progress }),
  /** Closes the configs projects of `session_ids`, open or still opening, and drops what they resolved. */
  closeProject: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EConfigsCommand.CLOSE_PROJECT, { sessionIds }),
  /** Finds where the open project writes a section, field or value, patches and archived configs included. */
  findDeclarations: (request: ConfigsFindDeclarationsRequest) =>
    __TAURI_INVOKE<SessionSnapshot<ConfigsDeclarationSearch>>(EConfigsCommand.FIND_DECLARATIONS, { request }),
  /** Formats the LTX configs of the roots as one commit; only one format or format check runs at a time. */
  formatDirectory: (request: ConfigsFormatRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<LtxProjectFormatResult>(EConfigsCommand.FORMAT_DIRECTORY, { request, jobId, progress }),
  /** Lists the findings of one resolved root, each with its file and line; the root is verified once and the result kept. */
  listFindings: (request: ConfigsListRequest) =>
    __TAURI_INVOKE<SessionSnapshot<Array<LtxAnchoredFinding>>>(EConfigsCommand.LIST_FINDINGS, { request }),
  /** Lists every section an entry point resolves to, by name and with counts. */
  listResolvedSections: (request: ConfigsListRequest) =>
    __TAURI_INVOKE<SessionSnapshot<LtxResolvedIndex>>(EConfigsCommand.LIST_RESOLVED_SECTIONS, { request }),
  /** Opens a configs project over the shared asset roots and lists its configs; it is read on the pool. */
  openProject: (request: ConfigsOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<ConfigsProjectDescriptor>>(EConfigsCommand.OPEN_PROJECT, { request }),
  /** Reads one config for the authored view: its lines, structure and own findings. */
  readDocument: (request: ConfigsReadDocumentRequest) =>
    __TAURI_INVOKE<SessionSnapshot<ConfigsDocument>>(EConfigsCommand.READ_DOCUMENT, { request }),
  /** Reads the bodies of the named sections of an entry point. */
  readResolvedSections: (request: ConfigsReadSectionsRequest) =>
    __TAURI_INVOKE<SessionSnapshot<Array<LtxResolvedSection>>>(EConfigsCommand.READ_RESOLVED_SECTIONS, { request }),
  /** Returns the scheme of one section and how the section measures against it. */
  readSectionScheme: (request: ConfigsReadSectionSchemeRequest) =>
    __TAURI_INVOKE<SessionSnapshot<LtxSectionSchemeReport | null>>(EConfigsCommand.READ_SECTION_SCHEME, { request }),
  /** Returns the newest configs project `tool` opened in the calling window, for a page that reloaded. */
  restoreProject: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<ConfigsProjectDescriptor>>(EConfigsCommand.RESTORE_PROJECT, { tool }),
  /** Verifies the LTX configs of the roots, archived ones included; only one verification runs at a time. */
  verifyDirectory: (request: ConfigsVerifyRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<LtxProjectVerifyResult>(EConfigsCommand.VERIFY_DIRECTORY, { request, jobId, progress }),
};

/** What each command of the `configs` plugin takes and resolves to, keyed by its wire name. */
export interface IConfigsCommandSignatures {
  [EConfigsCommand.CHECK_DIRECTORY_FORMAT]: IIpcCommandSignature<
    typeof configsCommands.checkDirectoryFormat,
    ["request", "jobId", "progress"]
  >;
  [EConfigsCommand.CLOSE_PROJECT]: IIpcCommandSignature<typeof configsCommands.closeProject, ["sessionIds"]>;
  [EConfigsCommand.FIND_DECLARATIONS]: IIpcCommandSignature<typeof configsCommands.findDeclarations, ["request"]>;
  [EConfigsCommand.FORMAT_DIRECTORY]: IIpcCommandSignature<
    typeof configsCommands.formatDirectory,
    ["request", "jobId", "progress"]
  >;
  [EConfigsCommand.LIST_FINDINGS]: IIpcCommandSignature<typeof configsCommands.listFindings, ["request"]>;
  [EConfigsCommand.LIST_RESOLVED_SECTIONS]: IIpcCommandSignature<
    typeof configsCommands.listResolvedSections,
    ["request"]
  >;
  [EConfigsCommand.OPEN_PROJECT]: IIpcCommandSignature<typeof configsCommands.openProject, ["request"]>;
  [EConfigsCommand.READ_DOCUMENT]: IIpcCommandSignature<typeof configsCommands.readDocument, ["request"]>;
  [EConfigsCommand.READ_RESOLVED_SECTIONS]: IIpcCommandSignature<
    typeof configsCommands.readResolvedSections,
    ["request"]
  >;
  [EConfigsCommand.READ_SECTION_SCHEME]: IIpcCommandSignature<typeof configsCommands.readSectionScheme, ["request"]>;
  [EConfigsCommand.RESTORE_PROJECT]: IIpcCommandSignature<typeof configsCommands.restoreProject, ["tool"]>;
  [EConfigsCommand.VERIFY_DIRECTORY]: IIpcCommandSignature<
    typeof configsCommands.verifyDirectory,
    ["request", "jobId", "progress"]
  >;
}
