import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/**
 * Command that reads the open sheet again from disk.
 */
export const RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/reload-sprite",
  category: EKeybindCommandCategory.APPLICATION,
  chords: ["F5"],
  description: "Reads the open sprite again from disk.",
  label: "Reload sprite",
});

/**
 * Command that saves the changes into the items' configs, and into the sheet file when its pictures or slots change.
 */
export const SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/save-sprite",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+s"],
  description: "Writes the changes into the items' configs, and into the sheet where its pictures or slots change.",
  label: "Save",
});

/**
 * Command that writes the shown sheet to another file, leaving the open sheet and the configs unchanged.
 */
export const SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/save-sprite-as",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+shift+s"],
  description: "Writes the sheet as it is shown, slots and pictures, to a texture or a PNG; nothing else is written.",
  label: "Save as…",
});

/**
 * Command that copies the selected slot's picture to the clipboard at its full resolution.
 */
export const COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/copy-picture",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+c"],
  description: "Puts the picture the selected slot shows on the clipboard. In a text field it copies text.",
  isNativeInText: true,
  label: "Copy picture",
});

/**
 * Command that pastes the clipboard's picture over the selected slot, scaled to fit, as an undoable step.
 */
export const PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/paste-picture",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+v"],
  description: "Gives the selected slot the clipboard's picture, scaled to fit. In a text field it pastes text.",
  isNativeInText: true,
  label: "Paste picture",
});

/**
 * Commands of the equipment sprite editor, added to the root ones.
 */
export const SPRITE_EQUIPMENT_EDITOR_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [
  RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND,
  COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
  PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
];
