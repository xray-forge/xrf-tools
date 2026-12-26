// Auto-generated rust bindings. Do not edit it manually.

import { Rect } from "#/types/xrf-math";
import { XrayLogicalPath } from "#/types/xrf-vfs";
import { WeaponAddons } from "#/types/xrf-weapon";

/** Field of [`INVENTORY_SECTION`] with the pixels per sheet cell; [`VANILLA_ICON_CELL_SIZE`] when absent. */
export const ICON_CELL_SIZE_FIELD = "icon_cell_size" as const;

/** Texture reference of the inventory icon sheet, hardcoded in the engine's `UIInventoryUtilities.cpp`. */
export const INVENTORY_ICON_SHEET_REFERENCE = "ui\\ui_icon_equipment" as const;

/** System config section with the inventory layout. */
export const INVENTORY_SECTION = "inventory" as const;

/** Every category, in display order. */
export const ITEM_CATEGORIES: Array<ItemCategoryEntry> = [
  { category: "artefacts", label: "Artefacts" },
  { category: "artefactContainers", label: "Artefact containers" },
  { category: "food", label: "Food" },
  { category: "drink", label: "Drink" },
  { category: "medicine", label: "Medicine" },
  { category: "devices", label: "Devices" },
  { category: "tools", label: "Tools" },
  { category: "repair", label: "Repair" },
  { category: "parts", label: "Parts" },
  { category: "miscellaneous", label: "Miscellaneous" },
  { category: "notes", label: "Notes" },
  { category: "quest", label: "Quest" },
  { category: "upgrades", label: "Upgrades" },
  { category: "helmets", label: "Helmets" },
  { category: "attachments", label: "Attachments" },
  { category: "outfitsLight", label: "Outfits (light)" },
  { category: "outfitsMedium", label: "Outfits (medium)" },
  { category: "outfitsHeavy", label: "Outfits (heavy)" },
  { category: "ammo", label: "Ammo" },
  { category: "melee", label: "Melee" },
  { category: "pistols", label: "Pistols" },
  { category: "shotguns", label: "Shotguns" },
  { category: "smg", label: "SMG" },
  { category: "rifles", label: "Rifles" },
  { category: "sniperRifles", label: "Sniper rifles" },
  { category: "explosives", label: "Explosives" },
  { category: "weaponAddons", label: "Weapon addons" },
  { category: "weaponsMiscellaneous", label: "Weapons (misc.)" },
  { category: "other", label: "Other" },
];

/** Directory of pictures rendered from models, below the textures; each file is named after its item's section. */
export const RENDERED_ITEM_ICON_DIRECTORY = "ui\\item_icons" as const;

/**
 * Pixels per sheet cell in X-Ray engines (`INV_GRID_WIDTH`), which support no other size.
 *
 * It is not a multiple of four, so icon boundaries do not align with the 4x4 blocks of a BC compressed sheet.
 */
export const VANILLA_ICON_CELL_SIZE: number = 50;

/** Inventory item as its config section describes it. */
export type Item = {
  section: string;
  category: ItemCategory;
  icon: ItemIcon;
  /** World model the section names; the tree may not hold it. */
  visual: XrayLogicalPath | null;
  /** Model render setting of the icon. */
  iconRender: ItemIconRender;
  /** Addons a weapon takes; `None` for an item that is not a weapon. */
  addons: WeaponAddons | null;
  /** Colour of the light the item gives off (`trail_light_color`), as artefacts do. */
  lightColor: [number | null, number | null, number | null] | null;
};

/**
 * Category of an item, read from `quest_item`, `kind`, `weapon_class` and `class`; [`Self::Other`] when none of them
 * gives one.
 */
export enum EItemCategory {
  ARTEFACTS = "artefacts",
  ARTEFACT_CONTAINERS = "artefactContainers",
  FOOD = "food",
  DRINK = "drink",
  MEDICINE = "medicine",
  DEVICES = "devices",
  TOOLS = "tools",
  REPAIR = "repair",
  PARTS = "parts",
  MISCELLANEOUS = "miscellaneous",
  NOTES = "notes",
  QUEST = "quest",
  UPGRADES = "upgrades",
  HELMETS = "helmets",
  ATTACHMENTS = "attachments",
  OUTFITS_LIGHT = "outfitsLight",
  OUTFITS_MEDIUM = "outfitsMedium",
  OUTFITS_HEAVY = "outfitsHeavy",
  AMMO = "ammo",
  MELEE = "melee",
  PISTOLS = "pistols",
  SHOTGUNS = "shotguns",
  SMG = "smg",
  RIFLES = "rifles",
  SNIPER_RIFLES = "sniperRifles",
  EXPLOSIVES = "explosives",
  WEAPON_ADDONS = "weaponAddons",
  WEAPONS_MISCELLANEOUS = "weaponsMiscellaneous",
  OTHER = "other",
}

/** Every `EItemCategory` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ItemCategory = `${EItemCategory}`;

/** Category table row, with the display name. */
export type ItemCategoryEntry = {
  category: ItemCategory;
  label: string;
};

/** Size of an item's icon in inventory cells, which are layout units rather than pixels. */
export type ItemCells = {
  columns: number;
  rows: number;
};

/** Inventory icon of an item: its size in cells and the source of its picture. */
export type ItemIcon = {
  cells: ItemCells;
  source: ItemIconSource;
};

/** Every `kind` the `ItemIconRender` union is told apart by, so a switch or a comparison names one. */
export enum EItemIconRender {
  /** Drawn as its category is, when the key is absent or empty. */
  CATEGORY = "category",
  /** Drawn as the section `name` says. The name is in lower case, and the section may not exist. */
  SECTION = "section",
  /** Never drawn from a model (`none`). */
  NEVER = "never",
}

/** Model render setting of an item's icon (`inv_icon_render`). */
export type ItemIconRender =
  /** Drawn as its category is, when the key is absent or empty. */
  | { kind: "category" }
  /** Drawn as the section `name` says. The name is in lower case, and the section may not exist. */
  | { kind: "section"; name: string }
  /** Never drawn from a model (`none`). */
  | { kind: "never" };

/** Every `kind` the `ItemIconSource` union is told apart by, so a switch or a comparison names one. */
export enum EItemIconSource {
  /** Whole texture named by the section's `inv_icon`; the tree may not hold it. */
  FILE = "file",
  /** Whole texture rendered from the item's model, found by the section's name. */
  RENDERED = "rendered",
  /** Cells of the inventory sheet. */
  SHEET = "sheet",
  /** No picture, only a section saying how to draw one from the model (`inv_icon_render`). */
  MODEL = "model",
}

/** Source of an item's picture. */
export type ItemIconSource =
  /** Whole texture named by the section's `inv_icon`; the tree may not hold it. */
  | { kind: "file"; texture: XrayLogicalPath }
  /** Whole texture rendered from the item's model, found by the section's name. */
  | { kind: "rendered"; texture: XrayLogicalPath }
  /** Cells of the inventory sheet. */
  | { kind: "sheet"; cells: Rect<number> }
  /** No picture, only a section saying how to draw one from the model (`inv_icon_render`). */
  | { kind: "model" };

/** Items of one tree, with the layout of its inventory sheet. */
export type ItemList = {
  /** Every item with an icon, in declaration order. */
  items: Array<Item>;
  /** Texture of the inventory sheet; the tree may not hold it. */
  sheet: XrayLogicalPath;
  /** Pixels per sheet cell. */
  cellSize: number;
};

/** Move of one item on the inventory sheet. */
export type ItemPlaceChange = {
  section: string;
  /** Cells as read, which the configs must still give. */
  read: Rect<number>;
  /** Cells to move to, of the same size. */
  place: Rect<number>;
};
