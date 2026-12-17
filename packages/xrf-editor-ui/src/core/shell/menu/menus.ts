import { defineMenu, IMenu } from "@/core/routing/menu-descriptor";

/** The window's first menu: what the open tool adds, then settings, then closing. */
export const FILE_MENU: IMenu<"settings" | "close"> = defineMenu({
  id: "shell/file",
  label: "File",
  sections: ["settings", "close"],
  extensionsBefore: "settings",
});

/** Beside File on every screen: undo and redo for the open document. */
export const EDIT_MENU: IMenu<"history"> = defineMenu({
  id: "shell/edit",
  label: "Edit",
  sections: ["history"],
});

/** The window's last menu: help for what is open, what the open tool adds, then where the project lives and what it is. */
export const HELP_MENU: IMenu<"help" | "about"> = defineMenu({
  id: "shell/help",
  label: "Help",
  sections: ["help", "about"],
  extensionsBefore: "about",
});
