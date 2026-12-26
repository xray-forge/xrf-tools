import { defineMenu, IMenu } from "@/core/routing/menu-descriptor";

/**
 * Menu with the commands of the open sheet and its selected picture.
 */
export const SPRITE_EQUIPMENT_EDITOR_MENU: IMenu<"sprite" | "picture"> = defineMenu({
  id: "sprite-equipment-editor/sprite",
  label: "Sprite",
  sections: ["sprite", "picture"],
});

/**
 * Menus the equipment sprite editor adds between File and Help.
 */
export const SPRITE_EQUIPMENT_EDITOR_MENUS: ReadonlyArray<IMenu> = [SPRITE_EQUIPMENT_EDITOR_MENU];
