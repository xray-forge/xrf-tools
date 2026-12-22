// Auto-generated rust bindings. Do not edit it manually.

import { AssetSource, ContentId } from "#/types/xrf-editor-core";
import { IconRenderConfig, ItemIconSettings, ItemRenderChange } from "#/types/xrf-icon-renderer";
import { JobOutcome } from "#/types/xrf-job";
import { Rect } from "#/types/xrf-math";
import { SessionId } from "#/types/xrf-session";
import { EquipmentSheetPicture, EquipmentSheetSize, EquipmentSlotEdits, EquipmentSprite } from "#/types/xrf-sprite";
import { XrayAsset, XrayLogicalPath, XrayRoots } from "#/types/xrf-vfs";

/** Making an equipment sprite sheet from its items, their models drawn. */
export const SPRITE_EQUIPMENT_JOB_COMPOSE = "sprite-equipment.compose" as const;

/** Packing loose inventory icons into an equipment sprite sheet. */
export const SPRITE_EQUIPMENT_JOB_PACK = "sprite-equipment.pack" as const;

/** One slot of a draft, and the image it shows. */
export type EquipmentDraftEntry = {
  /** What to ask its image by: its bytes' id, the same in every draft showing the same image. */
  imageId: ContentId;
  picture: EquipmentSheetPicture;
};

/** An item asked for whose configs could not be read. */
export type EquipmentItemFailure = {
  /** The section declaring the item. */
  section: string;
  reason: string;
};

/** A picture pasted over the slot an item lies in, which a save paints wherever the item lies. */
export type EquipmentItemPaste = {
  section: string;
  /** The pasted picture held. */
  pictureId: SessionId;
};

/** How the configs draw the items asked for, each read on its own: one whose configs are wrong fails alone. */
export type EquipmentItemsRead = {
  items: Array<ItemIconSettings>;
  failures: Array<EquipmentItemFailure>;
};

/** What a save of how items are drawn wrote, and those items as the files say once it did. */
export type EquipmentItemsSaved = {
  files: Array<XrayLogicalPath>;
  read: EquipmentItemsRead;
};

/** What a paste held: the size of the picture the clipboard had, before it was fitted to the slot. */
export type EquipmentPastedPictureMetadata = {
  width: number;
  height: number;
};

/** Every `kind` the `EquipmentPictureSource` union is told apart by, so a switch or a comparison names one. */
export enum EEquipmentPictureSource {
  /** The open sheet's pixels at `cells`, as its file holds them. */
  SHEET = "sheet",
  /** One image of a new sheet held. */
  DRAFT = "draft",
  /** A pasted picture held. */
  PASTED = "pasted",
}

/**
 * Where a picture copied from a sheet is shown: the pixels of some cells of the open sheet, an image of a new sheet
 * made, or a picture pasted.
 */
export type EquipmentPictureSource =
  /** The open sheet's pixels at `cells`, as its file holds them. */
  | { kind: "sheet"; sheetId: SessionId; cells: Rect<number> }
  /** One image of a new sheet held. */
  | { kind: "draft"; draftId: SessionId; imageId: ContentId }
  /** A pasted picture held. */
  | { kind: "pasted"; pictureId: SessionId };

/** Everything the editor is told about one draft. */
export type EquipmentSheetDraftMetadata = {
  /** The open sheet it was made for. */
  sheetId: SessionId;
  /** Pixels a grid cell spans on it. */
  density: number;
  /**
   * Pixels a grid cell spans as the configuration declares it: where `density` is another, the configuration has to
   * change with the sheet.
   */
  cellSize: number;
  width: number;
  height: number;
  /** What to ask the image lying under every slot by, as large as the sheet. */
  groundId: ContentId;
  /** Every slot, from the lowest to the topmost where they lie over each other. */
  entries: Array<EquipmentDraftEntry>;
  /** Where its items lie, which each shared slot shows and its cells, as it was drawn. */
  edits: EquipmentSlotEdits;
};

/** How making a sheet ended. */
export type EquipmentSheetDrafting = {
  /** The handle the draft is held under; none where the run was stopped, which lets go of no draft held before it. */
  sessionId: SessionId | null;
  outcome: JobOutcome;
  /** The sheet made; none where the run was stopped. */
  draft: EquipmentSheetDraftMetadata | null;
};

/** Where an opened sheet turned out to be, and whether anything can write there. */
export type EquipmentSheetLocation = {
  /** The sheet as the roots located it, or nothing for a file opened by path outside any tree. */
  asset: XrayAsset | null;
  /** Absolute path of the sheet, or nothing when it lives inside an archive volume. */
  path: string | null;
  /** Where a write to the sheet would land. */
  writeTarget: string | null;
};

/** Every `kind` the `EquipmentSheetSource` union is told apart by, so a switch or a comparison names one. */
export enum EEquipmentSheetSource {
  /** A loose `.dds` on disk, named by its filesystem path. */
  FILE = "file",
  /** A sheet of the roots, named by its engine reference such as `ui\ui_icon_equipment`. */
  ASSET = "asset",
}

/** Where an equipment sheet is read from. */
export type EquipmentSheetSource =
  /** A loose `.dds` on disk, named by its filesystem path. */
  | { kind: "file"; path: string }
  /** A sheet of the roots, named by its engine reference such as `ui\ui_icon_equipment`. */
  | { kind: "asset"; reference: string };

/** Everything the editor is told about one opened sheet. */
export type EquipmentSpriteMetadata = {
  /** What this open was asked to read, so a reload repeats the request rather than a reconstruction of it. */
  open: EquipmentSpriteOpen;
  /** Which copy of the sheet this is, and whether anything can write to it. */
  location: EquipmentSheetLocation;
  /** Why the configuration was not read, when it was asked for and could not be. */
  configError: string | null;
  /** Every section occupying a slot on the sheet, in the order the configuration declares them. */
  sprites: Array<EquipmentSprite>;
  /** Pixels a grid cell spans on the sheet, as the configuration declares it or as every X-Ray engine reads it. */
  cellSize: number;
  /** The sheet file's whole cells. */
  size: EquipmentSheetSize;
  /** Whether a new sheet can be made from the items it shows. */
  canCompose: boolean;
};

/** Everything one opening of a sheet was asked to read. */
export type EquipmentSpriteOpen = {
  /** Trees to search, and how each is read. */
  roots: XrayRoots;
  sheet: EquipmentSheetSource;
  /**
   * The `system.ltx` naming what sits on the sheet, a file or an entry point of the roots, or nothing to open it
   * unannotated.
   */
  config: AssetSource | null;
  /** Whether to resolve that configuration with the DLTX patch dialect. */
  isDltx: boolean;
};

/** Which open sheet to make anew, and how. */
export type SpriteEquipmentComposeRequest = {
  /** The handle the draft is held under. */
  sessionId: SessionId;
  /** The open sheet whose items are shown. */
  sheetId: SessionId;
  /** Pixels a grid cell of the new sheet spans. */
  density: number;
  /** How items not yet saved are drawn, by section, in place of their configs. */
  unsaved: { [key in string]: IconRenderConfig };
  /** Where items not yet saved lie, and which each shared slot shows. */
  edits: EquipmentSlotEdits;
};

/** A picture shown on a sheet put on the clipboard. */
export type SpriteEquipmentCopyRequest = {
  source: EquipmentPictureSource;
};

/** The complete identity and inputs of one sprite opening. */
export type SpriteEquipmentOpenRequest = {
  sessionId: SessionId;
} & EquipmentSpriteOpen;

/** What an equipment sprite pack was asked to do. */
export type SpriteEquipmentPackRequest = {
  /** Directory of loose icons to draw from. */
  sourcePath: string;
  /** Sheet to write. */
  outputPath: string;
  /** `system.ltx` declaring which icons exist and where they sit. */
  systemLtxPath: string;
  /** Whether to resolve that config with the DLTX patch dialect. */
  isDltx: boolean;
};

/** The clipboard's picture held as a slot's, fitted to its pixels. */
export type SpriteEquipmentPasteRequest = {
  /** The id the picture is held by. */
  sessionId: SessionId;
  /** Pixels of the slot it is pasted over, which it is fitted to whole and centred where its size is another. */
  width: number;
  height: number;
};

/** Which items of which draft to draw again, how, and where every item lies. */
export type SpriteEquipmentRedrawRequest = {
  /** The handle the draft with the item drawn again is held under. */
  sessionId: SessionId;
  /** The draft it is drawn again in, which stays as it was. */
  draftId: SessionId;
  /** The sections declaring the items. */
  sections: Array<string>;
  /** How items not yet saved are drawn, by section, in place of their configs. */
  unsaved: { [key in string]: IconRenderConfig };
  /**
   * Where items not yet saved lie, and which each shared slot shows: a slot whose items or pick these change is
   * composed again, one only laid elsewhere is moved.
   */
  edits: EquipmentSlotEdits;
};

/** A sheet written to a file of its own as an open one would be saved, leaving that one and the configs as they are. */
export type SpriteEquipmentSaveAsRequest = {
  /** The open sheet whose slots it lays out. */
  sheetId: SessionId;
  /** The new sheet whose pictures it shows, or none for the open sheet's own. */
  draftId: SessionId | null;
  /** Where items lie on it, and its cells where its grid changes. */
  edits: EquipmentSlotEdits;
  /** Pictures pasted over items' slots, painted wherever the items lie. */
  pastes: Array<EquipmentItemPaste>;
  /** The file written, a `.dds` or a `.png`, in place of one that is there. */
  path: string;
};

/** What the one Save of an open sheet writes, all or none: the sheet, and the configs of its items. */
export type SpriteEquipmentSaveRequest = {
  /** The open sheet, written over where its pictures or slots change. */
  sheetId: SessionId;
  /** The new sheet whose pictures it takes, or none to keep its own. */
  draftId: SessionId | null;
  /** How items are drawn from now on. */
  renders: Array<ItemRenderChange>;
  /** Where items lie from now on, every item of a slot moving with it, and the sheet's cells where its grid changes. */
  edits: EquipmentSlotEdits;
  /** Pictures pasted over items' slots, painted wherever the items lie. */
  pastes: Array<EquipmentItemPaste>;
  /** The items to answer as the files say once they are written. */
  sections: Array<string>;
};
