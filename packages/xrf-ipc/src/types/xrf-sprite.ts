// Auto-generated rust bindings. Do not edit it manually.

import { ItemPlaceChange } from "#/types/xrf-item";
import { JobOutcome } from "#/types/xrf-job";
import { Rect } from "#/types/xrf-math";

/** Record of what one slot of a composed sheet shows. */
export type EquipmentSheetPicture = {
  cells: Rect<number>;
  /** Sections of every item in the slot, in config order. */
  sections: Array<string>;
  content: SheetSlotContent;
};

/** Size of a sheet in whole cells. */
export type EquipmentSheetSize = {
  columns: number;
  rows: number;
};

/** Strength of a section's claim to its slot. */
export enum EEquipmentSlotClaim {
  /** The section resolves `$inventory_icon = true`, so the packing tools act on it. */
  DECLARED = "declared",
  /** The section positions itself on the grid but declares no icon of its own. */
  PROBABLE = "probable",
}

/** Every `EEquipmentSlotClaim` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EquipmentSlotClaim = `${EEquipmentSlotClaim}`;

/**
 * Unsaved changes to a sheet's layout: item places, the item each shared slot shows, and the sheet's size.
 *
 * A pick names an item, so it follows the item. No config stores picks, so a sheet composed without them chooses
 * again.
 */
export type EquipmentSlotEdits = {
  /** Items moved from the cells their configs give them. */
  places: Array<ItemPlaceChange>;
  /** Sections of items picked to be shown in their slots, at most one per slot. */
  picks: Array<string>;
  /** New size of the sheet, or `None` to keep its own. */
  size: EquipmentSheetSize | null;
};

/** Section with an icon on an equipment sheet. */
export type EquipmentSprite = {
  section: string;
  claim: EquipmentSlotClaim;
  /** Path of the section's icon when it overrides `<section>.dds` beside the source. */
  customIcon: string | null;
  /** Engine identity of the config whose header declares the section, where the resolution recorded one. */
  origin: string | null;
  /** Rectangle of the icon on the sheet, in cells. */
  cells: Rect<number>;
};

export type EquipmentSpritePackResult = {
  /** Whether the run finished or was cancelled between sections. */
  outcome: JobOutcome;
  duration: number;
  savedAt: string;
  savedWidth: number;
  savedHeight: number;
  /** Whether the icons were drawn over the sheet that was there, which keeps everything else it shows. */
  isUpdate: boolean;
  packedCount: number;
  skippedCount: number;
};

/** Every `kind` the `SheetSlotContent` union is told apart by, so a switch or a comparison names one. */
export enum ESheetSlotContent {
  /** Picture of one of its items. */
  SHOWN = "shown",
  /** Current picture of the slot, kept; `is_blank` when it showed nothing. */
  KEPT = "kept",
}

/** Content given to a slot of a composed sheet. */
export type SheetSlotContent =
  /** Picture of one of its items. */
  | {
      kind: "shown";
      section: string;
      source: ShownPictureSource;
      /** Other sections in the slot whose own pictures show something else. */
      unlike: Array<string>;
      /** Whether a person picked the item. */
      isPicked: boolean;
    }
  /** Current picture of the slot, kept; `is_blank` when it showed nothing. */
  | { kind: "kept"; reason: SlotKeptReason; isBlank: boolean };

/** Source of an item's picture on a composed sheet. */
export enum EShownPictureSource {
  /** Texture the item names for itself. */
  FILE = "file",
  /** Texture the tree already held, rendered from the item's model. */
  RENDERED = "rendered",
  /** Item's model, drawn for this sheet. */
  MODEL = "model",
}

/** Every `EShownPictureSource` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ShownPictureSource = `${EShownPictureSource}`;

/** Every `kind` the `SlotKeptReason` union is told apart by, so a switch or a comparison names one. */
export enum ESlotKeptReason {
  /** None of its items has a picture besides the sheet's. */
  UNPICTURED = "unpictured",
  /** No picture is shared by more than half of its items. */
  DISPUTED = "disputed",
  /** The picture of `section`, the chosen item, could not be read or drawn. */
  FAILED = "failed",
}

/** Reason a slot of a composed sheet keeps what it showed. */
export type SlotKeptReason =
  /** None of its items has a picture besides the sheet's. */
  | { kind: "unpictured" }
  /** No picture is shared by more than half of its items. */
  | { kind: "disputed" }
  /** The picture of `section`, the chosen item, could not be read or drawn. */
  | { kind: "failed"; section: string; error: string };
