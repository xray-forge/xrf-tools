import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { IEquipmentLayout, TEquipmentCell } from "@/core/sprite-equipment/lib";

/**
 * Row of the sprite list.
 */
export interface IEquipmentSpriteRow {
  sprite: EquipmentSprite;
  /** Top left cell of the sprite, selected when the row is clicked. */
  cell: TEquipmentCell;
}

/**
 * Lists the sprites of a sheet in declaration order.
 *
 * @param layout - Lattice of the sheet and its sprites, or null while nothing is open.
 * @param filter - Part of a section name or config path, in any case; empty matches every sprite.
 * @returns The matching rows.
 */
export function toEquipmentSpriteRows(layout: Nullable<IEquipmentLayout>, filter: string): Array<IEquipmentSpriteRow> {
  if (!layout) {
    return [];
  }

  const needle: string = filter.trim().toLowerCase();

  return layout.sprites
    .filter(
      (sprite: EquipmentSprite) =>
        !needle ||
        sprite.section.toLowerCase().includes(needle) ||
        (sprite.origin?.toLowerCase().includes(needle) ?? false)
    )
    .map((sprite: EquipmentSprite) => ({ sprite, cell: [sprite.cells.y, sprite.cells.x] as TEquipmentCell }));
}
