import { EMPTY_ARRAY } from "@xrf/collections";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { TEquipmentCell } from "@/core/sprite-equipment/lib/equipment";
import { IEquipmentGrid, isSpriteOutsideSheet, toEquipmentGrid } from "@/core/sprite-equipment/lib/grid";

/** Nothing occupies most cells, and every caller reads the same array back for them. */

/** One sheet as the editor reads it: the lattice, and what every cell of it holds. */
export interface IEquipmentLayout {
  /** The lattice the sheet is read through. */
  grid: IEquipmentGrid;
  /** Every section occupying a slot, in declaration order. */
  sprites: ReadonlyArray<EquipmentSprite>;
  /** The rectangles that leave the image, kept and reported rather than discarded. */
  outside: ReadonlyArray<EquipmentSprite>;
  /**  Rectangles covering a cell, in declaration order. */
  at(cell: TEquipmentCell): ReadonlyArray<EquipmentSprite>;
}

/**
 * Reads one sheet and the configuration's claims on it.
 *
 * @param width - Sheet width in pixels.
 * @param height - Sheet height in pixels.
 * @param size - Cell side in pixels.
 * @param sprites - Rectangles the configuration declares, measured in cells.
 * @returns The lattice and its sprites.
 */
export function toEquipmentLayout(
  width: number,
  height: number,
  size: number,
  sprites: ReadonlyArray<EquipmentSprite>
): IEquipmentLayout {
  const grid: IEquipmentGrid = toEquipmentGrid(width, height, size, sprites);

  // Sparse: a dense row-by-column array of Anomaly's lattice is over thirteen thousand entries to describe two
  // thousand rectangles, and every empty one of them is allocated and walked.
  const cells: Map<number, Array<EquipmentSprite>> = new Map();
  const outside: Array<EquipmentSprite> = [];

  for (const sprite of sprites) {
    if (isSpriteOutsideSheet(grid, sprite)) {
      outside.push(sprite);
    }

    for (let row = sprite.y; row < sprite.y + sprite.h; row++) {
      for (let column = sprite.x; column < sprite.x + sprite.w; column++) {
        const key: number = row * grid.columns + column;
        const held: Array<EquipmentSprite> | undefined = cells.get(key);

        if (held) {
          held.push(sprite);
        } else {
          cells.set(key, [sprite]);
        }
      }
    }
  }

  return {
    at([row, column]: TEquipmentCell): ReadonlyArray<EquipmentSprite> {
      // Unique per cell because the lattice spans every sprite it was built from, which is what building both
      // here guarantees.
      return cells.get(row * grid.columns + column) ?? EMPTY_ARRAY;
    },
    sprites,
    grid,
    outside,
  };
}
