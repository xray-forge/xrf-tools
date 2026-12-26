// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { ItemRequest } from "#/types/xrf-editor-items";
import { IconRenderConfig, ItemIconSettings } from "#/types/xrf-icon-renderer";
import { ItemList } from "#/types/xrf-item";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `items` plugin. */
export enum EItemsCommand {
  LIST_ITEMS = "plugin:items|list_items",
  READ_ICON = "plugin:items|read_icon",
  WRITE_ICON_SECTION = "plugin:items|write_icon_section",
}

/** Commands */
export const itemsCommands = {
  /** Lists every item the configs of `roots` declare, read afresh from disk. */
  listItems: (roots: XrayRoots) => __TAURI_INVOKE<ItemList>(EItemsCommand.LIST_ITEMS, { roots }),
  /** Reads an item and its icon render settings afresh from disk. */
  readIcon: (item: ItemRequest) => __TAURI_INVOKE<ItemIconSettings>(EItemsCommand.READ_ICON, { item }),
  /** Formats `config` as the config section `name`, which an item refers to by `inv_icon_render`. */
  writeIconSection: (name: string, config: IconRenderConfig) =>
    __TAURI_INVOKE<string>(EItemsCommand.WRITE_ICON_SECTION, { name, config }),
};

/** What each command of the `items` plugin takes and resolves to, keyed by its wire name. */
export interface IItemsCommandSignatures {
  [EItemsCommand.LIST_ITEMS]: IIpcCommandSignature<typeof itemsCommands.listItems, ["roots"]>;
  [EItemsCommand.READ_ICON]: IIpcCommandSignature<typeof itemsCommands.readIcon, ["item"]>;
  [EItemsCommand.WRITE_ICON_SECTION]: IIpcCommandSignature<typeof itemsCommands.writeIconSection, ["name", "config"]>;
}
