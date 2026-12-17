// Auto-generated rust bindings. Do not edit it manually.

import { invoke as __TAURI_INVOKE } from "#/invoke";
import { IIpcCommandSignature } from "#/signature";
import { ItemRequest, SavedIconRender } from "#/types/xrf-editor-items";
import { IconRenderConfig, ItemIconSettings } from "#/types/xrf-icon-renderer";
import { ItemList } from "#/types/xrf-item";
import { XrayRoots } from "#/types/xrf-vfs";

/** The wire name of every command of the `items` plugin. */
export enum EItemsCommand {
  LIST_ITEMS = "plugin:items|list_items",
  READ_ICON = "plugin:items|read_icon",
  SAVE_ICON_RENDER = "plugin:items|save_icon_render",
  WRITE_ICON_SECTION = "plugin:items|write_icon_section",
}

/** Commands */
export const itemsCommands = {
  /** Every item the configs of `roots` declare, read afresh from disk on the pool. */
  listItems: (roots: XrayRoots) => __TAURI_INVOKE<ItemList>(EItemsCommand.LIST_ITEMS, { roots }),
  /** An item and how its icon is drawn from a model, read afresh from disk on the pool. */
  readIcon: (item: ItemRequest) => __TAURI_INVOKE<ItemIconSettings>(EItemsCommand.READ_ICON, { item }),
  /**
   * Write how an item's icon is drawn into the configs declaring it, every other line of them as it was. Refused where
   * they lie in an archive, or are patched by DLTX files, which would have to be written instead.
   */
  saveIconRender: (item: ItemRequest, render: IconRenderConfig) =>
    __TAURI_INVOKE<SavedIconRender>(EItemsCommand.SAVE_ICON_RENDER, { item, render }),
  /** The section `name` an item's configs draw its icon by as `config` says, for an item to name (`inv_icon_render`). */
  writeIconSection: (name: string, config: IconRenderConfig) =>
    __TAURI_INVOKE<string>(EItemsCommand.WRITE_ICON_SECTION, { name, config }),
};

/** What each command of the `items` plugin takes and resolves to, keyed by its wire name. */
export interface IItemsCommandSignatures {
  [EItemsCommand.LIST_ITEMS]: IIpcCommandSignature<typeof itemsCommands.listItems, ["roots"]>;
  [EItemsCommand.READ_ICON]: IIpcCommandSignature<typeof itemsCommands.readIcon, ["item"]>;
  [EItemsCommand.SAVE_ICON_RENDER]: IIpcCommandSignature<typeof itemsCommands.saveIconRender, ["item", "render"]>;
  [EItemsCommand.WRITE_ICON_SECTION]: IIpcCommandSignature<typeof itemsCommands.writeIconSection, ["name", "config"]>;
}
