import { IKeybindCommand } from "@/core/commands";
import { FOCUS_SEARCH_KEYBIND_COMMAND } from "@/core/search/commands";

/**
 * Commands of the home screen, available while no tool is open.
 */
export const HOME_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [FOCUS_SEARCH_KEYBIND_COMMAND];
