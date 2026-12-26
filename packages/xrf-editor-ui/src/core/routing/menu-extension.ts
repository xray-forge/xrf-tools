import { EToolId } from "@/core/routing/tool";

import { createMenuSections, IMenu, IMenuSection } from "./menu-descriptor";

/**
 * Sections a tool adds to a menu it does not declare, such as File, while the tool is open.
 */
export interface IMenuExtension<S extends string = string> {
  /** Id of the menu the sections go into. */
  readonly menuId: string;
  /** Tool that adds them; its id prefixes each section's id, so they never clash with the menu's own. */
  readonly owner: EToolId;
  /** Sections by name, which contributions refer to. */
  readonly sections: { readonly [K in S]: IMenuSection };
  /** Sections in display order. */
  readonly sectionOrder: ReadonlyArray<IMenuSection>;
}

/**
 * Menu extension as authored.
 */
export interface IMenuExtensionInit<S extends string> {
  /** Tool that adds the sections. */
  owner: EToolId;
  /** Section names in display order, in kebab case. */
  sections: ReadonlyArray<S>;
}

/**
 * Declares sections a tool adds to another menu.
 *
 * @param menu - Menu the sections go into.
 * @param init - Tool that adds them, and their names.
 * @returns Frozen extension, whose `sections` contributions refer to.
 */
export function defineMenuExtension<S extends string>(menu: IMenu, init: IMenuExtensionInit<S>): IMenuExtension<S> {
  const sections: Record<S, IMenuSection> = createMenuSections(menu.id, init.sections, init.owner);

  return Object.freeze({
    menuId: menu.id,
    owner: init.owner,
    sectionOrder: Object.freeze(init.sections.map((name: S) => sections[name])),
    sections,
  });
}
