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
  /** Close the drafts `session_ids` name, made or being made, saved or not. */
  closeDraft: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_DRAFT, { sessionIds }),
  /** Close the pasted pictures `session_ids` name, saved or not. */
  closePictures: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_PICTURES, { sessionIds }),
  /** Close the sheets `session_ids` name, committed or opening; a closed one answers no read. */
  closeSprite: (sessionIds: Array<SessionId>) =>
    __TAURI_INVOKE<void>(ESpriteEquipmentCommand.CLOSE_SPRITE, { sessionIds }),
  /**
   * Make an open sheet anew from the items it shows, their models drawn, and hold it as a draft; nothing is written. A
   * run stopped holds none.
   */
  composeSprite: (request: SpriteEquipmentComposeRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<EquipmentSheetDrafting>(ESpriteEquipmentCommand.COMPOSE_SPRITE, { request, jobId, progress }),
  /** Put a picture a sheet shows on the clipboard, pixel for pixel. */
  copyPicture: (request: SpriteEquipmentCopyRequest) =>
    __TAURI_INVOKE<null>(ESpriteEquipmentCommand.COPY_PICTURE, { request }),
  /** Open an equipment sheet with the configuration naming what sits on it, read on the pool. */
  openSprite: (request: SpriteEquipmentOpenRequest) =>
    __TAURI_INVOKE<SessionSnapshot<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.OPEN_SPRITE, { request }),
  /** Draw every declared inventory icon into one equipment sprite sheet. */
  packSprite: (request: SpriteEquipmentPackRequest, jobId: string, progress: Channel<JobProgress>) =>
    __TAURI_INVOKE<EquipmentSpritePackResult>(ESpriteEquipmentCommand.PACK_SPRITE, { request, jobId, progress }),
  /**
   * Hold the clipboard's picture as one pasted over a slot of the request's pixels, fitted whole and centred where its
   * size is another; answers the size it had.
   */
  pastePicture: (request: SpriteEquipmentPasteRequest) =>
    __TAURI_INVOKE<EquipmentPastedPictureMetadata>(ESpriteEquipmentCommand.PASTE_PICTURE, { request }),
  /** How the configs of an open sheet's trees draw the items `sections`, as their files stand now, read on the pool. */
  readItems: (sheetId: SessionId, sections: Array<string>) =>
    __TAURI_INVOKE<EquipmentItemsRead>(ESpriteEquipmentCommand.READ_ITEMS, { sheetId, sections }),
  /**
   * Draw items of a draft again as their configs now say or as they are not yet saved, and every other drawn with them,
   * with every item laid and picked as the request says, held as a draft of its own; nothing is written. A slot composed
   * before as it now would be is taken from the content store rather than drawn.
   */
  redrawDraft: (request: SpriteEquipmentRedrawRequest) =>
    __TAURI_INVOKE<EquipmentSheetDraftMetadata>(ESpriteEquipmentCommand.REDRAW_DRAFT, { request }),
  /**
   * Read the sheet `previous_id` holds again, as it was asked for, into the new handle `session_id`; the previous handle
   * is left as it is, for the page to close once the reload is shown, and a failed reload leaves it untouched.
   */
  reloadSprite: (sessionId: SessionId, previousId: SessionId) =>
    __TAURI_INVOKE<SessionSnapshot<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.RELOAD_SPRITE, {
      sessionId,
      previousId,
    }),
  /** The sheet `tool` holds in the asking window, the newest it opened, for a page attaching to it after a reload. */
  restoreSprite: (tool: string) =>
    __TAURI_INVOKE<SessionRestore<EquipmentSpriteMetadata>>(ESpriteEquipmentCommand.RESTORE_SPRITE, { tool }),
  /**
   * Write an open sheet as it is edited, all or none: how its items are drawn and where they lie into the configs of
   * its trees, and the sheet itself where its pictures or slots change. Answers the files written and the items asked
   * for as the files say once they are.
   */
  saveItems: (request: SpriteEquipmentSaveRequest) =>
    __TAURI_INVOKE<EquipmentItemsSaved>(ESpriteEquipmentCommand.SAVE_ITEMS, { request }),
  /**
   * Write an open sheet as it is edited to a file of its own, a texture or a PNG as it is named, in place of one that is
   * there; the open sheet and the configs stay as they are.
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
