import { ReactNode } from "react";

import { IKeybindCommand } from "@/core/commands";
import { IMenuSection } from "@/core/routing/menu-descriptor";

/**
 * Kind of a menu row, which decides how it is drawn and what choosing it does.
 */
export enum EMenuEntryKind {
  COMMAND = "command",
  ACTION = "action",
  TOGGLE = "toggle",
  CHOICE = "choice",
  SUBMENU = "submenu",
}

/**
 * Entry that runs a keybind command, for any action with a chord.
 *
 * Its label and chord come from the command, and it is disabled while the command's handler refuses to run.
 */
export interface IMenuCommandEntry {
  readonly kind: EMenuEntryKind.COMMAND;
  readonly command: IKeybindCommand;
  /** Replaces the command's label while the command does something else, such as stopping a recording. */
  readonly label?: string;
  /** Returns such a label as the menu opens, for one that changes too often to publish, such as Undo with its step. */
  readonly getLabel?: () => string;
  /** Replaces the command's icon beside such a label. */
  readonly icon?: ReactNode;
}

/**
 * Entry that runs a closure, for an action without a chord, such as opening a dialog.
 */
export interface IMenuActionEntry {
  readonly kind: EMenuEntryKind.ACTION;
  /** Id as `<domain>/<verb-noun>`, like a keybind command's. */
  readonly id: string;
  /** Label, ending in "…" when choosing it asks for more input first. */
  readonly label: string;
  /** Icon in the menu's icon column. */
  readonly icon?: ReactNode;
  readonly isDisabled?: boolean;
  readonly onSelect: () => void;
}

/**
 * Entry that switches something on or off, drawn with its state.
 */
export interface IMenuToggleEntry {
  readonly kind: EMenuEntryKind.TOGGLE;
  /** Id as `<domain>/<verb-noun>`, like a keybind command's. */
  readonly id: string;
  readonly label: string;
  readonly isChecked: boolean;
  readonly isDisabled?: boolean;
  /** Command that switches the same from the keyboard, whose chord the row shows. */
  readonly command?: IKeybindCommand;
  readonly onToggle: () => void;
}

/**
 * Entry for one of several exclusive choices, drawn with a dot when chosen.
 */
export interface IMenuChoiceEntry {
  readonly kind: EMenuEntryKind.CHOICE;
  /** Id as `<domain>/<verb-noun>`, like a keybind command's. */
  readonly id: string;
  readonly label: string;
  /** Tooltip on what the choice shows and how to read it. */
  readonly description?: string;
  readonly isChosen: boolean;
  readonly isDisabled?: boolean;
  readonly onChoose: () => void;
}

/**
 * Entry that opens a submenu with its own sections.
 */
export interface IMenuSubmenuEntry {
  readonly kind: EMenuEntryKind.SUBMENU;
  /** Id as `<domain>/<noun>`, like a menu's. */
  readonly id: string;
  readonly label: string;
  readonly icon?: ReactNode;
  readonly isDisabled?: boolean;
  /** Entries of the submenu by section, with dividers between them; empty sections are dropped. */
  readonly sections: ReadonlyArray<ReadonlyArray<TMenuEntry>>;
}

/**
 * Row of a menu.
 */
export type TMenuEntry = IMenuCommandEntry | IMenuActionEntry | IMenuToggleEntry | IMenuChoiceEntry | IMenuSubmenuEntry;

/**
 * Entries one owner publishes into one section, in drawing order.
 */
export interface IMenuContribution {
  readonly section: IMenuSection;
  readonly entries: ReadonlyArray<TMenuEntry>;
}
