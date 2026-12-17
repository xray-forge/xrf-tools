// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { ItemList } from "#/types/xrf-editor-items";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `items` plugin. */
export enum EItemsCommand {
  LIST_ITEMS = "plugin:items|list_items",
}

/** Commands */
export const itemsCommands = {
  /** Every item the configs of `roots` declare, read afresh from disk on the pool. */
  listItems: (roots: XrayRoots) => __TAURI_INVOKE<ItemList>(EItemsCommand.LIST_ITEMS, { roots }),
};

/** What each command of the `items` plugin takes and resolves to, keyed by its wire name. */
export interface IItemsCommandSignatures {
  [EItemsCommand.LIST_ITEMS]: IIpcCommandSignature<typeof itemsCommands.listItems, ["roots"]>;
}
