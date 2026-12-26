import { defineMenu, IMenu } from "@/core/routing/menu-descriptor";
import { defineMenuExtension, IMenuExtension } from "@/core/routing/menu-extension";
import { EToolId } from "@/core/routing/tool";
import { FILE_MENU } from "@/core/shell/menu/menus";

/**
 * View menu of the level viewer: shading and overlays of the frame, then helpers and visibility of level objects.
 */
export const LEVEL_VIEWER_VIEW_MENU: IMenu<"frame" | "objects"> = defineMenu({
  id: "level-viewer/view",
  label: "View",
  sections: ["frame", "objects"],
});

/**
 * Actions menu of the level viewer: Capture ▸, then camera placement.
 */
export const LEVEL_VIEWER_ACTIONS_MENU: IMenu<"capture" | "camera"> = defineMenu({
  id: "level-viewer/actions",
  label: "Actions",
  sections: ["capture", "camera"],
});

/**
 * File menu section of the level viewer: export and import of the view.
 */
export const LEVEL_VIEWER_FILE_MENU_EXTENSION: IMenuExtension<"view"> = defineMenuExtension(FILE_MENU, {
  owner: EToolId.LEVEL_VIEWER,
  sections: ["view"],
});

/**
 * Sections that the level viewer adds to the core menus.
 */
export const LEVEL_VIEWER_MENU_EXTENSIONS: ReadonlyArray<IMenuExtension> = [LEVEL_VIEWER_FILE_MENU_EXTENSION];

/**
 * Menus that the level viewer adds between File and Help.
 */
export const LEVEL_VIEWER_MENUS: ReadonlyArray<IMenu> = [LEVEL_VIEWER_VIEW_MENU, LEVEL_VIEWER_ACTIONS_MENU];
