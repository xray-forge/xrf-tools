// Auto-generated rust bindings. Do not edit it manually.

import { XrayLogicalPath, XrayRoots } from "#/types/xrf-vfs";

/** One item of a tree, and how the tree's configs are read. */
export type ItemRequest = {
  roots: XrayRoots;
  /** Whether the configs resolve with the DLTX patch dialect. */
  isDltx: boolean;
  /** The section declaring the item. */
  section: string;
};

/** Where how an item's icon is drawn was saved. */
export type SavedIconRender = {
  /** The section saying it, which the item names. */
  section: string;
  /** The file that section is in. */
  path: XrayLogicalPath;
};
