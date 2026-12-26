// Auto-generated rust bindings. Do not edit it manually.

import { Channel } from "@tauri-apps/api/core";

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { SessionRestore } from "#/types/xrf-editor-core";
import {
  EquipmentItemsRead,
  EquipmentItemsSaved,
  EquipmentPastedPictureMetadata,
  EquipmentSheetDrafting,
  EquipmentSheetDraftMetadata,
  EquipmentSpriteMetadata,
  SpriteEquipmentComposeRequest,
  SpriteEquipmentCopyRequest,
  SpriteEquipmentOpenRequest,
  SpriteEquipmentPackRequest,
  SpriteEquipmentPasteRequest,
  SpriteEquipmentRedrawRequest,
  SpriteEquipmentSaveAsRequest,
  SpriteEquipmentSaveRequest,
} from "#/types/xrf-editor-sprite-equipment";
import { JobProgress } from "#/types/xrf-job";
import { SessionId, SessionSnapshot } from "#/types/xrf-session";
import { EquipmentSpritePackResult } from "#/types/xrf-sprite";

/** The wire name of every command of the `sprite-equipment` plugin. */
export enum ESpriteEquipmentCommand {
  CLOSE_DRAFT = "plugin:sprite-equipment|close_draft",
  CLOSE_PICTURES = "plugin:sprite-equipment|close_pictures",
  CLOSE_SPRITE = "plugin:sprite-equipment|close_sprite",
  COMPOSE_SPRITE = "plugin:sprite-equipment|compose_sprite",
  COPY_PICTURE = "plugin:sprite-equipment|copy_picture",
  OPEN_SPRITE = "plugin:sprite-equipment|open_sprite",
  PACK_SPRITE = "plugin:sprite-equipment|pack_sprite",
  PASTE_PICTURE = "plugin:sprite-equipment|paste_picture",
  READ_ITEMS = "plugin:sprite-equipment|read_items",
  REDRAW_DRAFT = "plugin:sprite-equipment|redraw_draft",
  RELOAD_SPRITE = "plugin:sprite-equipment|reload_sprite",
  RESTORE_SPRITE = "plugin:sprite-equipment|restore_sprite",
  SAVE_ITEMS = "plugin:sprite-equipment|save_items",
  SAVE_SHEET_AS = "plugin:sprite-equipment|save_sheet_as",
}

/** Commands */
export const spriteEquipmentCommands = {
  /** Closes the drafts in `session_ids`, composed or still composing, saved or not. */
  closeDraft: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_DRAFT, { sessionIds }),
  /** Closes the pasted pictures in `session_ids`, saved or not. */
  closePictures: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_PICTURES, { sessionIds }),
  /** Closes the sheets in `session_ids`, open or still opening. */
  closeSprite: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_SPRITE, { sessionIds }),
  /**
   * Composes a new sheet from the items of an open one, rendering their models, and holds it as a draft.
   *
   * Nothing is written, and a cancelled run leaves no draft.
   */
  composeSprite: (request: SpriteEquipmentComposeRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<EquipmentSheetDrafting>(ESpriteEquipmentCommand.COMPOSE_SPRITE, { request, jobId, progress }),
  /** Copies a picture shown on a sheet to the clipboard, pixel for pixel. */
  copyPicture: (request: SpriteEquipmentCopyRequest) =>
    __TAURI_INVOKE<null>(ESpriteEquipmentCommand.COPY_PICTURE, { request }),
  /** Opens an equipment sheet with the configuration that names its items. */
  openSprite: (request: SpriteEquipmentOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.OPEN_SPRITE, { request }),
  /** Packs every declared inventory icon into one equipment sprite sheet. */
  packSprite: (request: SpriteEquipmentPackRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<EquipmentSpritePackResult>(ESpriteEquipmentCommand.PACK_SPRITE, { request, jobId, progress }),
  /** Holds the clipboard's picture, fitted whole and centred in the requested slot size, and returns its original size. */
  pastePicture: (request: SpriteEquipmentPasteRequest) =>
    __TAURI_INVOKE<EquipmentPastedPictureMetadata>(ESpriteEquipmentCommand.PASTE_PICTURE, { request }),
  /** Reads the icon settings of the items `sections` from the current configs of an open sheet's roots. */
  readItems: (sheetId: SessionId, sections: Array<string>) =>
    __TAURI_INVOKE<EquipmentItemsRead>(ESpriteEquipmentCommand.READ_ITEMS, { sheetId, sections }),
  /**
   * Redraws items of a draft with their current or unsaved settings and the requested layout, as a new draft.
   *
   * Other items that share the render settings are redrawn too. Slots composed before with the same inputs come from the
   * content store. Nothing is written.
   */
  redrawDraft: (request: SpriteEquipmentRedrawRequest) =>
    __TAURI_INVOKE<EquipmentSheetDraftMetadata>(ESpriteEquipmentCommand.REDRAW_DRAFT, { request }),
  /**
   * Reads the sheet of `previous_id` again, with its original request, into the new handle `session_id`.
   *
   * The previous handle stays open and unchanged, also when the reload fails; the page closes it.
   */
  reloadSprite: (sessionId: SessionId, previousId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.RELOAD_SPRITE, {
      sessionId,
      previousId,
    }),
  /** Returns the newest sheet `tool` has open in the calling window, for a page attaching to it after a reload. */
  restoreSprite: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.RESTORE_SPRITE, { tool }),
  /**
   * Saves the edits of an open sheet in one commit: item renders and places into the configs, and the sheet when its
   * pictures or slots change.
   *
   * Returns the files written and the requested items, read again from the files.
   */
  saveItems: (request: SpriteEquipmentSaveRequest) =>
    __TAURI_INVOKE<EquipmentItemsSaved>(ESpriteEquipmentCommand.SAVE_ITEMS, { request }),
  /**
   * Writes an edited sheet to another file, a `.dds` or a `.png`, replacing an existing one.
   *
   * The open sheet and the configs stay unchanged.
   */
  saveSheetAs: (request: SpriteEquipmentSaveAsRequest) =>
    __TAURI_INVOKE<null>(ESpriteEquipmentCommand.SAVE_SHEET_AS, { request }),
};

/** What each command of the `sprite-equipment` plugin takes and resolves to, keyed by its wire name. */
export interface ISpriteEquipmentCommandSignatures {
  [ESpriteEquipmentCommand.CLOSE_DRAFT]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.closeDraft,
    ["sessionIds"]
  >;
  [ESpriteEquipmentCommand.CLOSE_PICTURES]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.closePictures,
    ["sessionIds"]
  >;
  [ESpriteEquipmentCommand.CLOSE_SPRITE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.closeSprite,
    ["sessionIds"]
  >;
  [ESpriteEquipmentCommand.COMPOSE_SPRITE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.composeSprite,
    ["request", "jobId", "progress"]
  >;
  [ESpriteEquipmentCommand.COPY_PICTURE]: IIpcCommandSignature<typeof spriteEquipmentCommands.copyPicture, ["request"]>;
  [ESpriteEquipmentCommand.OPEN_SPRITE]: IIpcCommandSignature<typeof spriteEquipmentCommands.openSprite, ["request"]>;
  [ESpriteEquipmentCommand.PACK_SPRITE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.packSprite,
    ["request", "jobId", "progress"]
  >;
  [ESpriteEquipmentCommand.PASTE_PICTURE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.pastePicture,
    ["request"]
  >;
  [ESpriteEquipmentCommand.READ_ITEMS]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.readItems,
    ["sheetId", "sections"]
  >;
  [ESpriteEquipmentCommand.REDRAW_DRAFT]: IIpcCommandSignature<typeof spriteEquipmentCommands.redrawDraft, ["request"]>;
  [ESpriteEquipmentCommand.RELOAD_SPRITE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.reloadSprite,
    ["sessionId", "previousId"]
  >;
  [ESpriteEquipmentCommand.RESTORE_SPRITE]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.restoreSprite,
    ["tool"]
  >;
  [ESpriteEquipmentCommand.SAVE_ITEMS]: IIpcCommandSignature<typeof spriteEquipmentCommands.saveItems, ["request"]>;
  [ESpriteEquipmentCommand.SAVE_SHEET_AS]: IIpcCommandSignature<
    typeof spriteEquipmentCommands.saveSheetAs,
    ["request"]
  >;
}
