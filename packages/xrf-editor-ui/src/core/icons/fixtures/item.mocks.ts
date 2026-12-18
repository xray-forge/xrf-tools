import { IconRenderConfig, ItemIconSettings } from "@xrf/ipc/types/xrf-icon-renderer";
import {
  EItemCategory,
  EItemIconRender,
  EItemIconSource,
  Item,
  ItemList,
  VANILLA_ICON_CELL_SIZE,
} from "@xrf/ipc/types/xrf-item";

import { DEFAULT_ICON_SETTINGS, toIconRender } from "@/core/icons/lib/icon-settings";
import { mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

/**
 * One item of the configs, a cell of the sheet its icon.
 *
 * @param section - Section describing it.
 * @param overrides - What this case varies.
 * @returns The item as the backend would report it.
 */
export function mockItem(section: string, overrides: Partial<Omit<Item, "section">> = {}): Item {
  return {
    section,
    category: EItemCategory.OTHER,
    icon: { cells: { columns: 1, rows: 1 }, source: { kind: EItemIconSource.SHEET, cells: mockRect() } },
    visual: null,
    iconRender: { kind: EItemIconRender.CATEGORY },
    addons: null,
    lightColor: null,
    ...overrides,
  };
}

/**
 * The items of one folder, on the sheet every game has.
 *
 * @param items - Items its configs declare.
 * @returns The list as the backend would answer it.
 */
export function mockItemList(items: Array<Item> = []): ItemList {
  return { cellSize: VANILLA_ICON_CELL_SIZE, items, sheet: "textures\\ui\\ui_icon_equipment.dds" };
}

/**
 * An item and how its icon is drawn: as any rifle's, unless the case says how its configs draw it.
 *
 * @param item - The item.
 * @param configured - How its configs draw it.
 * @param follows - The sections it is drawn as while its own says nothing of that.
 * @returns The answer as it crosses IPC.
 */
export function mockIconSettings(
  item: Item,
  configured: IconRenderConfig = toIconRender(DEFAULT_ICON_SETTINGS, { hiddenBones: [], visual: null }),
  follows: Array<string> = []
): ItemIconSettings {
  return {
    configured,
    follows,
    item,
    standard: toIconRender(DEFAULT_ICON_SETTINGS, { hiddenBones: [], visual: null }),
  };
}
