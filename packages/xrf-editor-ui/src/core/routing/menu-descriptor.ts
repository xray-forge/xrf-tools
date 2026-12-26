import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

/**
 * Section of a menu that entries are published into.
 */
export interface IMenuSection {
  readonly id: string;
  /** Id of the menu that shows the section. */
  readonly menuId: string;
}

/**
 * Top-level menu of the window's menubar.
 */
export interface IMenu<S extends string = string> {
  readonly id: string;
  readonly label: string;
  /** Sections by name, which contributions refer to. */
  readonly sections: { readonly [K in S]: IMenuSection };
  /** Sections in the order the menu shows them. */
  readonly sectionOrder: ReadonlyArray<IMenuSection>;
  /** Section that a tool's own sections go before, or null to put them last. */
  readonly extensionPoint: Nullable<IMenuSection>;
}

/**
 * Menu as authored.
 */
export interface IMenuInit<S extends string> {
  /** Id as `<domain>/<noun>` in kebab case, where the domain is the slug of the directory that declares it. */
  id: string;
  label: string;
  /** Section names in display order, in kebab case. */
  sections: ReadonlyArray<S>;
  /** Section that a tool's own sections go before; they go last when omitted. */
  extensionsBefore?: S;
}

const MENU_ID_PATTERN: RegExp = /^[a-z0-9]+(?:-[a-z0-9]+)*\/[a-z0-9]+(?:-[a-z0-9]+)*$/;

const SECTION_ID_PATTERN: RegExp = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

/**
 * Declares a top-level menu.
 *
 * @param init - Identity, name and sections of the menu.
 * @returns Frozen descriptor, whose `sections` contributions refer to.
 */
export function defineMenu<S extends string>(init: IMenuInit<S>): IMenu<S> {
  if (!MENU_ID_PATTERN.test(init.id)) {
    throw new XrfApplicationError(`Menu id '${init.id}' is not '<domain>/<noun>' in kebab case.`);
  }

  const sections: Record<S, IMenuSection> = createMenuSections(init.id, init.sections);

  return Object.freeze({
    id: init.id,
    label: init.label,
    sectionOrder: Object.freeze(init.sections.map((name: S) => sections[name])),
    sections,
    extensionPoint: init.extensionsBefore ? sections[init.extensionsBefore] : null,
  });
}

/**
 * Creates the sections one declaration adds to a menu.
 *
 * @param menuId - Menu the sections belong to.
 * @param names - Unique section names in display order, in kebab case.
 * @param owner - Slug that prefixes each id, for sections a tool adds to another menu.
 * @returns Frozen sections by name.
 */
export function createMenuSections<S extends string>(
  menuId: string,
  names: ReadonlyArray<S>,
  owner: Nullable<string> = null
): Record<S, IMenuSection> {
  if (names.length === 0) {
    throw new XrfApplicationError(`Menu '${menuId}' is given no section, so nothing could be published into it.`);
  }

  const sections: Partial<Record<S, IMenuSection>> = {};

  for (const name of names) {
    if (!SECTION_ID_PATTERN.test(name)) {
      throw new XrfApplicationError(`Menu '${menuId}' names section '${name}', which is not kebab case.`);
    }

    if (sections[name]) {
      throw new XrfApplicationError(`Menu '${menuId}' names section '${name}' twice.`);
    }

    sections[name] = Object.freeze({ id: owner ? `${owner}/${name}` : name, menuId });
  }

  return Object.freeze(sections as Record<S, IMenuSection>);
}

/**
 * Returns whether two sections have the same id in the same menu, even as different objects.
 */
export function isSameMenuSection(first: IMenuSection, second: IMenuSection): boolean {
  return first.menuId === second.menuId && first.id === second.id;
}
