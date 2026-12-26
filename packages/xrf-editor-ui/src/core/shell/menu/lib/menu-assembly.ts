import { Nullable } from "@xrf/types";

import { IMenu, IMenuSection, isSameMenuSection } from "@/core/routing/menu-descriptor";
import { IMenuExtension } from "@/core/routing/menu-extension";

import { IMenuContribution, TMenuEntry } from "./menu-entry";

/**
 * Menu ready to draw: its non-empty sections, each with its entries in publication order.
 */
export interface IAssembledMenu {
  readonly menu: IMenu;
  readonly sections: ReadonlyArray<ReadonlyArray<TMenuEntry>>;
}

/**
 * Arranges published entries in declared section order, dropping empty sections and menus.
 *
 * @param menus - Menus in bar order.
 * @param extensions - Sections the open tool adds to those menus.
 * @param contributions - Published entries, in publication order.
 * @returns The menus that have entries.
 */
export function assembleMenus(
  menus: ReadonlyArray<IMenu>,
  extensions: ReadonlyArray<IMenuExtension>,
  contributions: ReadonlyArray<IMenuContribution>
): Array<IAssembledMenu> {
  const assembled: Array<IAssembledMenu> = [];

  for (const menu of menus) {
    const sections: Array<ReadonlyArray<TMenuEntry>> = [];

    for (const section of toSectionOrder(menu, extensions)) {
      const entries: Array<TMenuEntry> = contributions
        .filter((it: IMenuContribution) => isSameMenuSection(it.section, section))
        .flatMap((it: IMenuContribution) => it.entries);

      if (entries.length > 0) {
        sections.push(entries);
      }
    }

    if (sections.length > 0) {
      assembled.push({ menu, sections });
    }
  }

  return assembled;
}

/**
 * Returns a menu's sections in order, with the added ones inserted at its extension point.
 *
 * @param menu - Menu to order.
 * @param extensions - Added sections of every menu.
 */
function toSectionOrder(menu: IMenu, extensions: ReadonlyArray<IMenuExtension>): ReadonlyArray<IMenuSection> {
  const added: Array<IMenuSection> = extensions
    .filter((it: IMenuExtension) => it.menuId === menu.id)
    .flatMap((it: IMenuExtension) => it.sectionOrder);

  if (added.length === 0) {
    return menu.sectionOrder;
  }

  const point: Nullable<IMenuSection> = menu.extensionPoint;
  const at: number = point
    ? menu.sectionOrder.findIndex((it: IMenuSection) => isSameMenuSection(it, point))
    : menu.sectionOrder.length;

  return [...menu.sectionOrder.slice(0, at), ...added, ...menu.sectionOrder.slice(at)];
}
