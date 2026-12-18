// Auto-generated rust bindings. Do not edit it manually.

import { ItemPlaceChange } from "#/types/xrf-item";
import { JobOutcome } from "#/types/xrf-job";
import { Rect } from "#/types/xrf-math";

/** What became of one slot of a composed sheet. */
export type EquipmentSheetPicture = {
  cells: Rect<number>;
  /** Every item in the slot, in the order the configs declare them. */
  sections: Array<string>;
  content: SheetSlotContent;
};

/** A sheet's size in whole cells, as a person grows or shrinks its grid. */
export type EquipmentSheetSize = {
  columns: number;
  rows: number;
};

/** How strongly a section claims the slot it names. */
export enum EEquipmentSlotClaim {
  /** The section resolves `$inventory_icon = true`, so the packing tools act on it. */
  DECLARED = "declared",
  /** The section positions itself on the grid but declares no icon of its own. */
  PROBABLE = "probable",
}

/** Every `EEquipmentSlotClaim` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EquipmentSlotClaim = `${EEquipmentSlotClaim}`;

/**
 * What a person changed of a sheet's layout and has not saved: where items lie, which item a shared slot shows, and how
 * many cells the sheet has.
 * A pick names the item shown, so it follows the item wherever it is laid; no config holds one, so a sheet made again
 * without it chooses again.
 */
export type EquipmentSlotEdits = {
  /** Items laid elsewhere than their configs lay them. */
  places: Array<ItemPlaceChange>;
  /** Items a person picked to be shown in the slot they lie in, one a slot at most. */
  picks: Array<string>;
  /** The sheet's cells where its grid is grown or shrunk; none keeps the sheet's own. */
  size: EquipmentSheetSize | null;
};

/** A section that occupies part of an equipment sheet. */
export type EquipmentSprite = {
  section: string;
  claim: EquipmentSlotClaim;
  /** Where the section reads its icon from, when it overrides the default of `<section>.dds` beside the source. */
  customIcon: string | null;
  /** Engine identity of the config whose header declared the section, where the resolution stamped one. */
  origin: string | null;
  /** Where its icon lies on the sheet, in cells. */
  cells: Rect<number>;
};

export type EquipmentSpritePackResult = {
  /** Whether the run drew every section or was stopped between them. */
  outcome: JobOutcome;
  duration: number;
  savedAt: string;
  savedWidth: number;
  savedHeight: number;
  packedCount: number;
  skippedCount: number;
};

/** Every `kind` the `SheetSlotContent` union is told apart by, so a switch or a comparison names one. */
export enum ESheetSlotContent {
  /** The picture of one of its items. */
  SHOWN = "shown",
  /** Nothing, so it keeps what it showed, if anything. */
  KEPT = "kept",
}

/** What a slot of a composed sheet was given. */
export type SheetSlotContent =
  /** The picture of one of its items. */
  | {
      kind: "shown";
      section: string;
      source: ShownPictureSource;
      /** The others in the slot whose own pictures are of something else. */
      unlike: Array<string>;
      /** Whether a person picked it among those sharing the slot. */
      isPicked: boolean;
    }
  /** Nothing, so it keeps what it showed, if anything. */
  | { kind: "kept"; reason: SlotKeptReason; isBlank: boolean };

/** Where the picture of an item on a composed sheet came from. */
export enum EShownPictureSource {
  /** The texture the item names for itself. */
  FILE = "file",
  /** The texture rendered from its model that the tree already held. */
  RENDERED = "rendered",
  /** Its model, drawn for this sheet. */
  MODEL = "model",
}

/** Every `EShownPictureSource` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ShownPictureSource = `${EShownPictureSource}`;

/** Every `kind` the `SlotKeptReason` union is told apart by, so a switch or a comparison names one. */
export enum ESlotKeptReason {
  /** None of its items has a picture besides the sheet's. */
  UNPICTURED = "unpictured",
  /** Its items' pictures are of different things, and no one of them is of most. */
  DISPUTED = "disputed",
  /** The picture of `section`, the item chosen, could not be had. */
  FAILED = "failed",
}

/** Why a slot of a composed sheet keeps what it showed. */
export type SlotKeptReason =
  /** None of its items has a picture besides the sheet's. */
  | { kind: "unpictured" }
  /** Its items' pictures are of different things, and no one of them is of most. */
  | { kind: "disputed" }
  /** The picture of `section`, the item chosen, could not be had. */
  | { kind: "failed"; section: string; error: string };
