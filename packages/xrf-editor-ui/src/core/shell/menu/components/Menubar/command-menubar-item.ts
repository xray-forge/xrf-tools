import { Nullable } from "@xrf/types";
import { IMenubarItem } from "@xrf/ui/shell/menubar";

import { IKeybindCommand, KeybindCommandsService } from "@/core/commands";
import { formatChord, KeymapService, parseChord } from "@/core/keybinds";

/**
 * Creates the menu row of a command: its label, icon and first reachable chord, disabled while it cannot run.
 *
 * @param command - Command the menu offers.
 * @param commandsService - Runs the command and tells whether it can run.
 * @param keymapService - Gives the command's chord.
 */
export function toCommandMenubarItem(
  command: IKeybindCommand,
  commandsService: KeybindCommandsService,
  keymapService: KeymapService
): IMenubarItem {
  return {
    id: command.id,
    label: command.label,
    icon: command.icon,
    shortcut: toCommandShortcut(command, keymapService),
    isDisabled: !commandsService.isAvailable(command),
    onSelect: () => commandsService.execute(command),
  };
}

/**
 * Formats the command's first reachable chord for a menu row, or returns null when none reaches it.
 */
export function toCommandShortcut(command: IKeybindCommand, keymapService: KeymapService): Nullable<string> {
  const [chord] = keymapService.getReachableChords(command);

  return chord ? formatChord(parseChord(chord)) : null;
}
