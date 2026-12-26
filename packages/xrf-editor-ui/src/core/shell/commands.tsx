import { RedoIcon } from "@xrf/ui/icons/redo";
import { UndoIcon } from "@xrf/ui/icons/undo";

import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/**
 * Closes the open tool and returns to all tools, asking first about unsaved work.
 */
export const CLOSE_TOOL_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.APPLICATION,
  chords: ["mod+w"],
  description: "Closes the open tool and goes back to all tools, asking first about unsaved work.",
  id: "shell/close-tool",
  label: "Close",
});

/**
 * Undoes the last change to the open document.
 */
export const UNDO_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+z"],
  description: "Takes back the last change to the open document. In a text field it takes back typing.",
  icon: <UndoIcon />,
  id: "shell/undo",
  isNativeInText: true,
  isRepeatable: true,
  label: "Undo",
});

/**
 * Redoes the last undone change.
 */
export const REDO_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+shift+z", "mod+y"],
  description: "Makes the change last taken back again.",
  icon: <RedoIcon />,
  id: "shell/redo",
  isNativeInText: true,
  isRepeatable: true,
  label: "Redo",
});

/**
 * Keybind commands of the shell, available on every screen.
 */
export const SHELL_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [
  CLOSE_TOOL_KEYBIND_COMMAND,
  UNDO_KEYBIND_COMMAND,
  REDO_KEYBIND_COMMAND,
];
