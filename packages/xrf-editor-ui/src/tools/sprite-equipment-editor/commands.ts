import { defineKeybindCommand, EKeybindCommandCategory, IKeybindCommand } from "@/core/commands";

/** Reads the open sprite again from disk. */
export const RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/reload-sprite",
  category: EKeybindCommandCategory.APPLICATION,
  chords: ["F5"],
  description: "Reads the open sprite again from disk.",
  label: "Reload sprite",
});

/** Writes the open sheet as it is edited over itself and into its items' configs, asking first where the sheet is. */
export const SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/save-sprite",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+s"],
  description: "Writes the changes into the items' configs, and into the sheet where its pictures or slots change.",
  label: "Save",
});

/** Writes the open sheet as it is edited to a file of its own, leaving it and the configs as they are. */
export const SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/save-sprite-as",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+shift+s"],
  description: "Writes the sheet as it is shown, slots and pictures, to a texture or a PNG; nothing else is written.",
  label: "Save as…",
});

/** Puts the picture shown in the selected slot on the clipboard, pixel for pixel. */
export const COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/copy-picture",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+c"],
  description: "Puts the picture the selected slot shows on the clipboard. In a text field it copies text.",
  isNativeInText: true,
  label: "Copy picture",
});

/** Shows the clipboard's picture in the selected slot, fitted to it, as a step a save writes into the sheet. */
export const PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND: IKeybindCommand = defineKeybindCommand({
  id: "sprite-equipment-editor/paste-picture",
  category: EKeybindCommandCategory.EDITING,
  chords: ["mod+v"],
  description: "Gives the selected slot the clipboard's picture, scaled to fit. In a text field it pastes text.",
  isNativeInText: true,
  label: "Paste picture",
});

/** Commands reachable inside the equipment sprite editor, beside the root ones. */
export const SPRITE_EQUIPMENT_EDITOR_KEYBIND_COMMANDS: ReadonlyArray<IKeybindCommand> = [
  RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND,
  COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
  PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
];
