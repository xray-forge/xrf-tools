import { XrfApplicationError } from "@xrf/errors";
import { ReactNode } from "react";

/**
 * Group of a keybind command in listings.
 */
export enum EKeybindCommandCategory {
  /** Actions on the tool as a whole, such as opening, closing and repacking. */
  APPLICATION = "application",
  /** Changes to the open document. */
  EDITING = "editing",
  HELP = "help",
  /** Moves between tools, documents and panels. */
  NAVIGATION = "navigation",
  /** Changes to what is drawn, without changing the document. */
  VIEW = "view",
}

/**
 * Heading of each category, in the order listings show them.
 */
export const KEYBIND_COMMAND_CATEGORY_LABELS: Readonly<Record<EKeybindCommandCategory, string>> = {
  [EKeybindCommandCategory.APPLICATION]: "Application",
  [EKeybindCommandCategory.NAVIGATION]: "Navigation",
  [EKeybindCommandCategory.EDITING]: "Editing",
  [EKeybindCommandCategory.VIEW]: "View",
  [EKeybindCommandCategory.HELP]: "Help",
};

/**
 * Format of a command id, `<domain>/<verb-noun>` in kebab case.
 *
 * The domain is the slug of the directory that declares the command, so two tools may both declare a `repack`.
 */
const KEYBIND_COMMAND_ID_PATTERN: RegExp = /^[a-z0-9]+(?:-[a-z0-9]+)*\/[a-z0-9]+(?:-[a-z0-9]+)*$/;

/**
 * Identity and presentation of one keybind command, which a person invokes.
 *
 * It is not a `CommandBus` message, which services send each other and no listing shows.
 */
export interface IKeybindCommand {
  readonly id: string;
  /** Short imperative label, as a palette or a shortcuts table shows it. */
  readonly label: string;
  readonly description: string;
  readonly category: EKeybindCommandCategory;
  /** Icon for surfaces that draw commands. */
  readonly icon?: ReactNode;
  /**
   * Default chords in preference order, as text that `core/keybinds` parses.
   */
  readonly chords: ReadonlyArray<string>;
  /** Whether the command runs again while its chord is held. */
  readonly isRepeatable?: boolean;
  /**
   * Whether the webview keeps these chords in a text field.
   *
   * Elsewhere the command takes the chord even when nothing runs, or the webview would act on a field without focus.
   */
  readonly isNativeInText?: boolean;
}

/**
 * Keybind command as authored, before defaults are filled in.
 */
export interface IKeybindCommandInit extends Omit<IKeybindCommand, "chords"> {
  chords?: ReadonlyArray<string>;
}

/**
 * Declares a keybind command.
 *
 * @param init - Identity and presentation of the command.
 * @returns Frozen descriptor, which `@KeybindCommand` takes as its token.
 */
export function defineKeybindCommand(init: IKeybindCommandInit): IKeybindCommand {
  if (!KEYBIND_COMMAND_ID_PATTERN.test(init.id)) {
    throw new XrfApplicationError(`Keybind command id '${init.id}' is not '<domain>/<verb-noun>' in kebab case.`);
  }

  return Object.freeze({ ...init, chords: Object.freeze([...(init.chords ?? [])]) });
}

/**
 * Returns the query type that asks whether a command is enabled.
 */
export function toKeybindCommandEnabledQuery(descriptor: IKeybindCommand): string {
  return `${descriptor.id}#enabled`;
}
