// Auto-generated rust bindings. Do not edit it manually.

import { Rect } from "#/types/xrf-math";
import { XrayLogicalPath } from "#/types/xrf-vfs";
import { WeaponAddons } from "#/types/xrf-weapon";

/** Its field giving the pixels a cell spans on the sheet, [`VANILLA_ICON_CELL_SIZE`] where it is absent. */
export const ICON_CELL_SIZE_FIELD = "icon_cell_size" as const;

/** The sheet the engine binds every inventory icon from, hardcoded in `UIInventoryUtilities.cpp`. */
export const INVENTORY_ICON_SHEET_REFERENCE = "ui\\ui_icon_equipment" as const;

/** The system config's section saying how the inventory is laid out. */
export const INVENTORY_SECTION = "inventory" as const;

/** Every category, in the order the lists of items show them. */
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

/** Where the pictures rendered from models lie, under the textures, each named for its item's section. */
export const RENDERED_ITEM_ICON_DIRECTORY = "ui\\item_icons" as const;

/**
 * Pixels a cell spans on the sheet of every X-Ray game (`INV_GRID_WIDTH`), whose engines read no other.
 *
 * It is no multiple of four, so icon boundaries do not align with the 4x4 blocks of a BC compressed sheet.
 */
export const VANILLA_ICON_CELL_SIZE: number = 50;

/** An inventory item as its section describes it to whoever shows it. */
export type Item = {
  section: string;
  category: ItemCategory;
  icon: ItemIcon;
  /** The model it lies in the world as, where it names one; whether a tree holds it is not looked up. */
  visual: XrayLogicalPath | null;
  /** Whether its icon may be drawn from a model, and what says how. */
  iconRender: ItemIconRender;
  /** The addons a weapon takes; none for an item that is no weapon. */
  addons: WeaponAddons | null;
  /** The colour of the light it gives off, where its section names one (`trail_light_color`), as an artefact's does. */
  lightColor: [number | null, number | null, number | null] | null;
};

/**
 * What sort of item a section makes: by its `kind`, then its `weapon_class`, then its `class`. A section none of them
 * places is [`Self::Other`].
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

/** Category table row: what every view calls a category. */
export type ItemCategoryEntry = {
  category: ItemCategory;
  label: string;
};

/** How many inventory cells an item takes: units of layout, whatever the pixels of its picture. */
export type ItemCells = {
  columns: number;
  rows: number;
};

/** An item's inventory icon: the cells it takes, and the picture drawn over them. */
export type ItemIcon = {
  cells: ItemCells;
  source: ItemIconSource;
};

/** Every `kind` the `ItemIconRender` union is told apart by, so a switch or a comparison names one. */
export enum EItemIconRender {
  /** Its configs say nothing, so it is drawn as its category is. */
  CATEGORY = "category",
  /**
   * As the section `name` says, spelled in lower case as section names are kept; whether the configs hold it is not
   * looked up.
   */
  SECTION = "section",
  /** Never (`none`): it keeps the picture it has. */
  NEVER = "never",
}

/** Whether an item's icon may be drawn from a model, and what says how (`inv_icon_render`). */
export type ItemIconRender =
  /** Its configs say nothing, so it is drawn as its category is. */
  | { kind: "category" }
  /**
   * As the section `name` says, spelled in lower case as section names are kept; whether the configs hold it is not
   * looked up.
   */
  | { kind: "section"; name: string }
  /** Never (`none`): it keeps the picture it has. */
  | { kind: "never" };

/** Every `kind` the `ItemIconSource` union is told apart by, so a switch or a comparison names one. */
export enum EItemIconSource {
  /** The whole of a texture the section names for itself (`inv_icon`); whether a tree holds it is not looked up. */
  FILE = "file",
  /** The whole of a texture rendered from the item's model, found by its section. */
  RENDERED = "rendered",
  /** These cells of the inventory sheet. */
  SHEET = "sheet",
  /** No picture of any kind: the section says how to draw one from a model (`inv_icon_render`), and nothing else shows. */
  MODEL = "model",
}

/** Where an item's picture comes from. */
export type ItemIconSource =
  /** The whole of a texture the section names for itself (`inv_icon`); whether a tree holds it is not looked up. */
  | { kind: "file"; texture: XrayLogicalPath }
  /** The whole of a texture rendered from the item's model, found by its section. */
  | { kind: "rendered"; texture: XrayLogicalPath }
  /** These cells of the inventory sheet. */
  | { kind: "sheet"; cells: Rect<number> }
  /** No picture of any kind: the section says how to draw one from a model (`inv_icon_render`), and nothing else shows. */
  | { kind: "model" };

/** The items of one tree, and the sheet those without a picture of their own lie on. */
export type ItemList = {
  /** Every item with an icon, in the order the configs declare them. */
  items: Array<Item>;
  /** The texture of the inventory sheet; whether the tree holds it is not looked up. */
  sheet: XrayLogicalPath;
  /** Pixels a cell spans on that sheet. */
  cellSize: number;
};

/** One item laid elsewhere on the inventory sheet: the cells its configs were read to give it, and those it is to have. */
export type ItemPlaceChange = {
  section: string;
  /** Its cells as read, which the configs have to say still. */
  read: Rect<number>;
  /** Its cells from now on, as many as those read. */
  place: Rect<number>;
};
