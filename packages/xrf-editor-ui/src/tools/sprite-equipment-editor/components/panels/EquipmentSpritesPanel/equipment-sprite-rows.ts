import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { IEquipmentLayout, TEquipmentCell } from "@/core/sprite-equipment/lib";

/** One sprite as the list shows it, with the cell revealing it lands on. */
export interface IEquipmentSpriteRow {
  sprite: EquipmentSprite;
  /** Top left cell of the rectangle, which is where revealing this row goes. */
  cell: TEquipmentCell;
}

/**
 * Every sprite of a sheet, in declaration order, filtered by what someone typed.
 *
 * @param layout - The lattice and its sprites, or null while nothing is open.
 * @param filter - What to match, or empty for everything.
 * @returns The rows to list.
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
