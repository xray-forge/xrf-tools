import { Nullable } from "@xrf/types";
import { ReactNode } from "react";

/**
 * Menu row that runs an action when chosen.
 */
export interface IMenubarItem {
  id: string;
  label: string;
  /** Longer text shown in the row's tooltip, beside the menu. */
  description?: string;
  /** Icon of the row; a switch draws its check mark there instead. */
  icon?: ReactNode;
  /** Shortcut text at the row's end. */
  shortcut?: Nullable<string>;
  isDisabled?: boolean;
  /** State of a row drawn as a switch; unset for a plain action. */
  isChecked?: boolean;
  /** Whether the switch is one of several exclusive choices, marked by a dot instead of a check. */
  isExclusive?: boolean;
  onSelect: () => void;
}

/**
 * Menu row that opens a submenu beside it.
 */
export interface IMenubarSubmenu {
  id: string;
  label: string;
  icon?: ReactNode;
  isDisabled?: boolean;
  /** Sections of the submenu, with a divider between each. */
  sections: ReadonlyArray<ReadonlyArray<TMenubarEntry>>;
}

/**
 * Row of a menubar's menu.
 */
export type TMenubarEntry = IMenubarItem | IMenubarSubmenu;

/**
 * Top-level menu of a menubar.
 */
export interface IMenubarMenu {
  id: string;
  label: string;
  /** Returns the menu's sections; called while the menu is open, so its rows show the state of that moment. */
  getSections: () => ReadonlyArray<ReadonlyArray<TMenubarEntry>>;
}

/**
 * Returns whether a menu row opens a submenu.
 */
export function isMenubarSubmenu(entry: TMenubarEntry): entry is IMenubarSubmenu {
  return "sections" in entry;
}
