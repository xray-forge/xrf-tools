import { defineMenu, IMenu } from "@/core/routing/menu-descriptor";

/**
 * First menu of the window: the open tool's sections, then settings and closing.
 */
export const FILE_MENU: IMenu<"settings" | "close"> = defineMenu({
  id: "shell/file",
  label: "File",
  sections: ["settings", "close"],
  extensionsBefore: "settings",
});

/**
 * Second menu of the window: undo and redo of the open document.
 */
export const EDIT_MENU: IMenu<"history"> = defineMenu({
  id: "shell/edit",
  label: "Edit",
  sections: ["history"],
});

/**
 * Last menu of the window: help, the open tool's sections, then links about the project.
 */
export const HELP_MENU: IMenu<"help" | "about"> = defineMenu({
  id: "shell/help",
  label: "Help",
  sections: ["help", "about"],
  extensionsBefore: "about",
});
