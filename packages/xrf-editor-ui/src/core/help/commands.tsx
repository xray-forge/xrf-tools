import { HelpOutlineOutlinedIcon as HelpOutlineIcon } from "@xrf/ui/icons/help-outline-outlined";

import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/**
 * Command that opens the current tool's help.
 */
export const OPEN_TOOL_HELP_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.HELP,
  chords: ["F1"],
  description: "Opens help for the tool that is open.",
  icon: <HelpOutlineIcon />,
  id: "help/open",
  label: "Help",
});

/**
 * Commands of the help domain, reachable from every tool that has help.
 */
export const HELP_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [OPEN_TOOL_HELP_KEYBIND_COMMAND];
