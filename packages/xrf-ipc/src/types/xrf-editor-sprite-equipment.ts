// Auto-generated rust bindings. Do not edit it manually.

import { AssetSource, ContentId } from "#/types/xrf-editor-core";
import { IconRenderConfig, ItemIconSettings, ItemRenderChange } from "#/types/xrf-icon-renderer";
import { JobOutcome } from "#/types/xrf-job";
import { Rect } from "#/types/xrf-math";
import { SessionId } from "#/types/xrf-session";
import { EquipmentSheetPicture, EquipmentSheetSize, EquipmentSlotEdits, EquipmentSprite } from "#/types/xrf-sprite";
import { XrayAsset, XrayLogicalPath, XrayRoots } from "#/types/xrf-vfs";

/** Logical path of the config that names the sheet's items in a game's data. */
export const EQUIPMENT_CONFIG_LOGICAL_PATH = "configs\\system.ltx" as const;

/** Composing an equipment sprite sheet from its items, with their models rendered. */
export const SPRITE_EQUIPMENT_JOB_COMPOSE = "sprite-equipment.compose" as const;

/** Packing loose inventory icons into an equipment sprite sheet. */
export const SPRITE_EQUIPMENT_JOB_PACK = "sprite-equipment.pack" as const;

/** Slot of a draft and its image. */
export type EquipmentDraftEntry = {
  /** Id of the image, derived from its bytes and so shared by drafts showing the same image. */
  imageId: ContentId;
  picture: EquipmentSheetPicture;
};

/** Requested item whose configs could not be read. */
export type EquipmentItemFailure = {
  /** Section that declares the item. */
  section: string;
  reason: string;
};

/** Picture pasted over an item's slot, painted by a save wherever the item then lies. */
export type EquipmentItemPaste = {
  section: string;
  /** Handle of the pasted picture. */
  pictureId: SessionId;
};

/** Icon settings of the requested items; an item with broken configs fails alone. */
export type EquipmentItemsRead = {
  items: Array<ItemIconSettings>;
  failures: Array<EquipmentItemFailure>;
};

/** Files written by a save, and the requested items read again after it. */
export type EquipmentItemsSaved = {
  files: Array<XrayLogicalPath>;
  read: EquipmentItemsRead;
};

/** Size of a pasted picture on the clipboard, before it was fitted to the slot. */
export type EquipmentPastedPictureMetadata = {
  width: number;
  height: number;
};

/** Every `kind` the `EquipmentPictureSource` union is told apart by, so a switch or a comparison names one. */
export enum EEquipmentPictureSource {
  /** Pixels of the open sheet at `cells`, as in its file. */
  SHEET = "sheet",
  /** Image of a draft. */
  DRAFT = "draft",
  /** Pasted picture. */
  PASTED = "pasted",
}

/** Source of a picture to copy. */
export type EquipmentPictureSource =
  /** Pixels of the open sheet at `cells`, as in its file. */
  | { kind: "sheet"; sheetId: SessionId; cells: Rect<number> }
  /** Image of a draft. */
  | { kind: "draft"; draftId: SessionId; imageId: ContentId }
  /** Pasted picture. */
  | { kind: "pasted"; pictureId: SessionId };

/** Description of a draft for the page. */
export type EquipmentSheetDraftMetadata = {
  /** Open sheet the draft was composed for. */
  sheetId: SessionId;
  /** Pixels per grid cell in the draft. */
  density: number;
  /** Pixels per grid cell in the configuration. When `density` differs, the configuration must change with the sheet. */
  cellSize: number;
  width: number;
  height: number;
  /** Id of the image under every slot, as large as the sheet. */
  groundId: ContentId;
  /** Slots from the lowest to the topmost, where they overlap. */
  entries: Array<EquipmentDraftEntry>;
  /** Item places, picks and size the draft was composed with. */
  edits: EquipmentSlotEdits;
};

/** Result of composing a sheet. */
export type EquipmentSheetDrafting = {
  /** Handle of the draft, or `None` for a cancelled run, which leaves earlier drafts open. */
  sessionId: SessionId | null;
  outcome: JobOutcome;
  /** Composed draft, or `None` for a cancelled run. */
  draft: EquipmentSheetDraftMetadata | null;
};

/** Location of an opened sheet and its write target. */
export type EquipmentSheetLocation = {
  /** Asset found in the roots, or `None` for a file opened by its path. */
  asset: XrayAsset | null;
  /** Absolute path of the sheet, or `None` inside an archive. */
  path: string | null;
  /** Path a write to the sheet lands at, or `None` when it cannot be written. */
  writeTarget: string | null;
};

/** Every `kind` the `EquipmentSheetSource` union is told apart by, so a switch or a comparison names one. */
export enum EEquipmentSheetSource {
  /** Loose `.dds` on disk, by its filesystem path. */
  FILE = "file",
  /** Sheet of the roots, by its engine reference such as `ui\ui_icon_equipment`. */
  ASSET = "asset",
}

/** Source of an equipment sheet. */
export type EquipmentSheetSource =
  /** Loose `.dds` on disk, by its filesystem path. */
  | { kind: "file"; path: string }
  /** Sheet of the roots, by its engine reference such as `ui\ui_icon_equipment`. */
  | { kind: "asset"; reference: string };

/** Description of an opened sheet for the page. */
export type EquipmentSpriteMetadata = {
  /** Inputs of the opening, repeated by a reload. */
  open: EquipmentSpriteOpen;
  /** Location of the sheet and its write target. */
  location: EquipmentSheetLocation;
  /** Error of the configuration, when it was requested and could not be read. */
  configError: string | null;
  /** Sections with a slot on the sheet, in the order the configuration declares them. */
  sprites: Array<EquipmentSprite>;
  /** Pixels per grid cell, from the configuration or the engine's default. */
  cellSize: number;
  /** Size of the sheet in whole cells. */
  size: EquipmentSheetSize;
  /** Whether a new sheet can be composed from the items. */
  canCompose: boolean;
};

/** Inputs of opening an equipment sheet. */
export type EquipmentSpriteOpen = {
  /** Roots to search, with their mount modes. */
  roots: XrayRoots;
  sheet: EquipmentSheetSource;
  /**
   * The `system.ltx` that names the sheet's items, a file or an entry point of the roots, or `None` to open the sheet
   * without items.
   */
  config: AssetSource | null;
  /** Whether to resolve the configuration with the DLTX patch dialect. */
  isDltx: boolean;
};

/** Request to compose an open sheet anew from its items. */
export type SpriteEquipmentComposeRequest = {
  /** Handle for the new draft. */
  sessionId: SessionId;
  /** Open sheet whose items are drawn. */
  sheetId: SessionId;
  /** Pixels per grid cell of the new sheet. */
  density: number;
  /** Unsaved render settings by section, used instead of the configs. */
  unsaved: { [key in string]: IconRenderConfig };
  /** Unsaved item places, picks of shared slots and sheet size. */
  edits: EquipmentSlotEdits;
};

/** Request to copy a picture of a sheet to the clipboard. */
export type SpriteEquipmentCopyRequest = {
  source: EquipmentPictureSource;
};

/** Request to open an equipment sheet. */
export type SpriteEquipmentOpenRequest = {
  sessionId: SessionId;
} & EquipmentSpriteOpen;

/** Request to pack loose icons into an equipment sheet. */
export type SpriteEquipmentPackRequest = {
  /** Directory of the loose icons. */
  sourcePath: string;
  /** Path of the sheet to write. */
  outputPath: string;
  /** Path of the `system.ltx` that declares the icons and their places. */
  systemLtxPath: string;
  /** Whether to resolve the config with the DLTX patch dialect. */
  isDltx: boolean;
};

/** Request to paste the clipboard's picture over a slot. */
export type SpriteEquipmentPasteRequest = {
  /** Handle for the pasted picture. */
  sessionId: SessionId;
  /** Slot width in pixels. A picture of another size is fitted whole and centred. */
  width: number;
  height: number;
};

/** Request to redraw items of a draft and change its layout. */
export type SpriteEquipmentRedrawRequest = {
  /** Handle for the new draft. */
  sessionId: SessionId;
  /** Draft to start from, which stays unchanged. */
  draftId: SessionId;
  /** Sections of the items to render again. */
  sections: Array<string>;
  /** Unsaved render settings by section, used instead of the configs. */
  unsaved: { [key in string]: IconRenderConfig };
  /**
   * Unsaved item places, picks of shared slots and sheet size.
   *
   * A slot whose items or pick change is composed again; a slot with only a new place is moved.
   */
  edits: EquipmentSlotEdits;
};

/** Request to write an edited sheet to another file, leaving the open sheet and the configs unchanged. */
export type SpriteEquipmentSaveAsRequest = {
  /** Open sheet whose slots are laid out. */
  sheetId: SessionId;
  /** Draft whose pictures are written, or `None` for the open sheet's own. */
  draftId: SessionId | null;
  /** Item places, and the sheet size when it changes. */
  edits: EquipmentSlotEdits;
  /** Pictures pasted over items, painted wherever the items lie. */
  pastes: Array<EquipmentItemPaste>;
  /** Path of the `.dds` or `.png` to write, replacing an existing file. */
  path: string;
};

/** Request to save an open sheet and the configs of its items in one commit. */
export type SpriteEquipmentSaveRequest = {
  /** Open sheet, overwritten when its pictures or slots change. */
  sheetId: SessionId;
  /** Draft whose pictures are written, or `None` to keep the sheet's own. */
  draftId: SessionId | null;
  /** New render settings of items. */
  renders: Array<ItemRenderChange>;
  /** New item places, moving every item of a slot together, and the sheet size when it changes. */
  edits: EquipmentSlotEdits;
  /** Pictures pasted over items, painted wherever the items lie. */
  pastes: Array<EquipmentItemPaste>;
  /** Sections of the items to return, read again after the save. */
  sections: Array<string>;
};
