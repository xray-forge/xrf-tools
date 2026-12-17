// Auto-generated rust bindings. Do not edit it manually.

import { XrayRoots } from "#/types/xrf-vfs";

/** One item of a tree, and how the tree's configs are read. */
export type ItemRequest = {
  roots: XrayRoots;
  /** Whether the configs resolve with the DLTX patch dialect. */
  isDltx: boolean;
  /** The section declaring the item. */
  section: string;
};
