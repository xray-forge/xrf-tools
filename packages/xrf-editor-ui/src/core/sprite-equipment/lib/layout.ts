import { EMPTY_ARRAY } from "@xrf/collections";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { TEquipmentCell } from "@/core/sprite-equipment/lib/equipment";
import { IEquipmentGrid, isOutsideSheet, toEquipmentGrid } from "@/core/sprite-equipment/lib/grid";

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

  // Sparse: a dense row-by-column array of a large sheet's lattice is over thirteen thousand entries to describe two
  // thousand rectangles, and every empty one of them is allocated and walked.
  const cells: Map<number, Array<EquipmentSprite>> = new Map();
  const outside: Array<EquipmentSprite> = [];

  for (const sprite of sprites) {
    const claimed: Rect<number> = sprite.cells;

    if (isOutsideSheet(grid, claimed)) {
      outside.push(sprite);
    }

    for (let row = claimed.y; row < claimed.y + claimed.height; row++) {
      for (let column = claimed.x; column < claimed.x + claimed.width; column++) {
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
