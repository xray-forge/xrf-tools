import { SettingsIcon } from "@xrf/ui/icons/settings";

import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/**
 * Command that opens the settings dialog at its last section.
 */
export const OPEN_SETTINGS_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.APPLICATION,
  chords: ["mod+,"],
  description: "Opens the settings dialog at the section it was left on.",
  icon: <SettingsIcon />,
  id: "settings/open",
  label: "Settings",
});

/**
 * Commands of the settings dialog, reachable from every screen.
 */
export const SETTINGS_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [OPEN_SETTINGS_KEYBIND_COMMAND];
