// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { DialogDescriptor, DialogProjectDescriptor, DialogProjectMode } from "#/types/xrf-dialog";
import { SessionRestore } from "#/types/xrf-editor-core";
import { DialogsOpenRequest, DialogsReadRequest } from "#/types/xrf-editor-dialogs";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `dialogs` plugin. */
export enum EDialogsCommand {
  CLOSE_PROJECT = "plugin:dialogs|close_project",
  DETECT_MODE = "plugin:dialogs|detect_mode",
  GET_DIALOG = "plugin:dialogs|get_dialog",
  OPEN_PROJECT = "plugin:dialogs|open_project",
  RESTORE_PROJECT = "plugin:dialogs|restore_project",
}

/** Commands */
export const dialogsCommands = {
  /** Closes the dialogs projects of `session_ids`, opened or still opening. */
  closeProject: (sessionIds: Array<SessionId>) => __TAURI_INVOKE<void>(EDialogsCommand.CLOSE_PROJECT, { sessionIds }),
  /** Detects the dialogs layout of `roots`, which the open form preselects. */
  detectMode: (roots: XrayRoots) => __TAURI_INVOKE<DialogProjectMode>(EDialogsCommand.DETECT_MODE, { roots }),
  /** Returns one dialog with every phrase it declares. */
  getDialog: (request: DialogsReadRequest) => __TAURI_INVOKE<DialogDescriptor>(EDialogsCommand.GET_DIALOG, { request }),
  /** Opens a dialogs project, reading every dialog file and string table it holds. */
  openProject: (request: DialogsOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<DialogProjectDescriptor>>(EDialogsCommand.OPEN_PROJECT, { request }),
  /** Returns the newest dialogs project `tool` opened in the calling window, so a reloaded page can attach to it. */
  restoreProject: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<DialogProjectDescriptor>>(EDialogsCommand.RESTORE_PROJECT, { tool }),
};

/** What each command of the `dialogs` plugin takes and resolves to, keyed by its wire name. */
export interface IDialogsCommandSignatures {
  [EDialogsCommand.CLOSE_PROJECT]: IIpcCommandSignature<typeof dialogsCommands.closeProject, ["sessionIds"]>;
  [EDialogsCommand.DETECT_MODE]: IIpcCommandSignature<typeof dialogsCommands.detectMode, ["roots"]>;
  [EDialogsCommand.GET_DIALOG]: IIpcCommandSignature<typeof dialogsCommands.getDialog, ["request"]>;
  [EDialogsCommand.OPEN_PROJECT]: IIpcCommandSignature<typeof dialogsCommands.openProject, ["request"]>;
  [EDialogsCommand.RESTORE_PROJECT]: IIpcCommandSignature<typeof dialogsCommands.restoreProject, ["tool"]>;
}
