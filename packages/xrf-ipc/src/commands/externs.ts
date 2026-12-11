// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionRestore } from "#/types/xrf-editor-core";
import { ExternSourceContent, ExternsProject } from "#/types/xrf-externs";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";

/** The wire name of every command of the `externs` plugin. */
export enum EExternsCommand {
  CLOSE_PROJECT = "plugin:externs|close_project",
  EXPORT_MANIFEST = "plugin:externs|export_manifest",
  GET_SOURCE = "plugin:externs|get_source",
  OPEN_PROJECT = "plugin:externs|open_project",
  RESTORE_PROJECT = "plugin:externs|restore_project",
}

/** Commands */
export const externsCommands = {
  /** Close the externs projects `session_ids` name, committed or opening; a closed one answers no read. */
  closeProject: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EExternsCommand.CLOSE_PROJECT, { sessionIds }),
  /** Write the manifest of every extern the project `session_id` holds to `path`, in the format its extension names. */
  exportManifest: (sessionId: SessionId, path: string) =>
    __TAURI_INVOKE<null>(EExternsCommand.EXPORT_MANIFEST, { sessionId, path }),
  /** Read the source the extern `name` is declared in, from the project `session_id` holds. */
  getSource: (sessionId: SessionId, name: string) =>
    __TAURI_INVOKE<ExternSourceContent>(EExternsCommand.GET_SOURCE, { sessionId, name }),
  /**
   * Open the scripts project at `project_path` and parse every extern it declares, answering the whole project, which
   * the page lists in full.
   */
  openProject: (sessionId: SessionId, projectPath: string) =>
    __TAURI_INVOKE<SessionSnapshot<ExternsProject>>(EExternsCommand.OPEN_PROJECT, { sessionId, projectPath }),
  /**
   * The externs project `tool` holds in the asking window, the newest it opened, for a page attaching to it after a
   * reload.
   */
  restoreProject: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<ExternsProject>>(EExternsCommand.RESTORE_PROJECT, { tool }),
};

/** What each command of the `externs` plugin takes and resolves to, keyed by its wire name. */
export interface IExternsCommandSignatures {
  [EExternsCommand.CLOSE_PROJECT]: IIpcCommandSignature<typeof externsCommands.closeProject, ["sessionIds"]>;
  [EExternsCommand.EXPORT_MANIFEST]: IIpcCommandSignature<typeof externsCommands.exportManifest, ["sessionId", "path"]>;
  [EExternsCommand.GET_SOURCE]: IIpcCommandSignature<typeof externsCommands.getSource, ["sessionId", "name"]>;
  [EExternsCommand.OPEN_PROJECT]: IIpcCommandSignature<
    typeof externsCommands.openProject,
    ["sessionId", "projectPath"]
  >;
  [EExternsCommand.RESTORE_PROJECT]: IIpcCommandSignature<typeof externsCommands.restoreProject, ["tool"]>;
}
