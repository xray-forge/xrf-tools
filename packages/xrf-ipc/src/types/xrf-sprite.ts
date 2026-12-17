// Auto-generated rust bindings. Do not edit it manually.

import { JobOutcome } from "#/types/xrf-job";
import { XrayLogicalPath } from "#/types/xrf-vfs";
import { WeaponAddons } from "#/types/xrf-weapon";

/** Every item kind, in the order they are listed. */
export const EQUIPMENT_ITEM_KINDS: Array<EquipmentItemKindEntry> = [
  { kind: "weapon", label: "Weapons" },
  { kind: "addon", label: "Weapon addons" },
  { kind: "ammo", label: "Ammo" },
  { kind: "explosive", label: "Explosives" },
  { kind: "outfit", label: "Outfits" },
  { kind: "helmet", label: "Helmets" },
  { kind: "artefact", label: "Artefacts" },
  { kind: "device", label: "Devices" },
  { kind: "consumable", label: "Food and medicine" },
  { kind: "other", label: "Other" },
];

/**
 * Inventory icon coordinates are expressed in grid cells rather than pixels, so every `inv_grid_*` value is
 * multiplied by this to reach the sprite sheet.
 *
 * Note it is not a multiple of four, so icon boundaries do not align with the 4x4 blocks of a BC compressed sheet.
 */
export const INVENTORY_ICON_GRID_SQUARE_BASE: number = 50;

/** The sheet the engine binds every inventory icon from, hardcoded in `UIInventoryUtilities.cpp`. */
export const INVENTORY_ICON_SHEET_REFERENCE = "ui\\ui_icon_equipment" as const;

/** What sort of item an inventory icon shows, as broadly as one look or one way of standing suits the sort. */
export enum EEquipmentItemKind {
  WEAPON = "weapon",
  /** A scope, a silencer or a launcher, worn by a weapon. */
  ADDON = "addon",
  AMMO = "ammo",
  EXPLOSIVE = "explosive",
  OUTFIT = "outfit",
  HELMET = "helmet",
  ARTEFACT = "artefact",
  DEVICE = "device",
  /** Food, drink and medicine. */
  CONSUMABLE = "consumable",
  /** Papers, keys, quest items and anything the others do not place. */
  OTHER = "other",
}

/** Every `EEquipmentItemKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EquipmentItemKind = `${EEquipmentItemKind}`;

/** Item kind table row: what every view calls a kind. */
export type EquipmentItemKindEntry = {
  kind: EquipmentItemKind;
  /** What its items are listed under. */
  label: string;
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

/** A section that occupies part of an equipment sheet. */
export type EquipmentSprite = {
  section: string;
  claim: EquipmentSlotClaim;
  kind: EquipmentItemKind;
  /** The model the section lies in the world as, where it names one; whether a tree holds it is not looked up. */
  visual: XrayLogicalPath | null;
  /** The addons a weapon takes; none for an item that is no weapon. */
  addons: WeaponAddons | null;
  /** Where the section reads its icon from, when it overrides the default of `<section>.dds` beside the source. */
  customIcon: string | null;
  /** Engine identity of the config whose header declared the section, where the resolution stamped one. */
  origin: string | null;
  x: number;
  y: number;
  w: number;
  h: number;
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
