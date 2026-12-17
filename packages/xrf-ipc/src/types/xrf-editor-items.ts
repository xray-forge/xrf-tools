// Auto-generated rust bindings. Do not edit it manually.

import { Item } from "#/types/xrf-item";
import { XrayLogicalPath } from "#/types/xrf-vfs";

/** The items of one tree, and the sheet those without a picture of their own lie on. */
export type ItemList = {
  /** Every item with an icon, in the order the configs declare them. */
  items: Array<Item>;
  /** The texture of the inventory sheet; whether the tree holds it is not looked up. */
  sheet: XrayLogicalPath;
  /** Pixels a cell spans on that sheet. */
  cellSize: number;
};
