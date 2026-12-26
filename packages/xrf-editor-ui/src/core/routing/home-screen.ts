import { InjectionToken } from "@wirestate/core";

import { IKeybindCommand } from "@/core/commands/lib/command-descriptor";
import { IToolHelp } from "@/core/routing/tool";

/**
 * Commands and help of the home screen, as a tool's metadata declares its own.
 */
export interface IHomeScreen {
  readonly keybindCommands: ReadonlyArray<IKeybindCommand>;
  readonly help: IToolHelp;
}

/**
 * Token for the home screen's declarations, bound by the root container.
 *
 * The keymap and help read them through it, since importing the home screen would be circular.
 */
export const HOME_SCREEN: InjectionToken<IHomeScreen> = new InjectionToken<IHomeScreen>("HOME_SCREEN");
