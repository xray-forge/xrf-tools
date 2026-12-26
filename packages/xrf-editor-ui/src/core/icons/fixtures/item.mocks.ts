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
 * Creates an item whose icon is one cell of the sheet.
 *
 * @param section - Section describing it.
 * @param overrides - Fields to replace.
 * @returns The item as the backend reports it.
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
 * Creates the item list of one folder, on the standard icon sheet.
 *
 * @param items - Items its configs declare.
 * @returns The list as the backend answers it.
 */
export function mockItemList(items: Array<Item> = []): ItemList {
  return { cellSize: VANILLA_ICON_CELL_SIZE, items, sheet: "textures\\ui\\ui_icon_equipment.dds" };
}

/**
 * Creates an item with its icon settings, a rifle's by default.
 *
 * @param item - The item.
 * @param configured - Icon settings its configs give.
 * @param follows - Sections whose icon settings it uses when its own section gives none.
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
