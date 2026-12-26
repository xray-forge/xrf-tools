import { IKeybindCommand } from "@/core/commands/lib/command-descriptor";
import { HELP_KEYBIND_COMMANDS } from "@/core/help/commands";
import { SETTINGS_KEYBIND_COMMANDS } from "@/core/settings-dialog/commands";
import { SHELL_KEYBIND_COMMANDS } from "@/core/shell/commands";

/**
 * Commands available on every screen.
 *
 * A command that only some screens handle belongs to those screens, so it leaves the keymap with them.
 */
export const ROOT_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [
  ...SHELL_KEYBIND_COMMANDS,
  ...SETTINGS_KEYBIND_COMMANDS,
  ...HELP_KEYBIND_COMMANDS,
];
