import { EMPTY_ARRAY } from "@xrf/collections";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { TEquipmentCell } from "@/core/sprite-equipment/lib/equipment";
import { IEquipmentGrid, isOutsideSheet, toEquipmentGrid } from "@/core/sprite-equipment/lib/grid";

/**
 * Lattice of a sheet with the sprites in each cell.
 */
export interface IEquipmentLayout {
  /** Lattice of the sheet. */
  grid: IEquipmentGrid;
  /** Sprite of every section with a slot, in declaration order. */
  sprites: ReadonlyArray<EquipmentSprite>;
  /** Sprites that reach outside the image. */
  outside: ReadonlyArray<EquipmentSprite>;
  /**
   * Returns the sprites that cover a cell, in declaration order.
   */
  at(cell: TEquipmentCell): ReadonlyArray<EquipmentSprite>;
}

/**
 * Builds the layout of a sheet from the rectangles its configuration declares.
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

  // Sparse, because most of a large sheet's cells are empty: about two thousand rectangles in over thirteen thousand
  // cells.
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
      // The key is unique per cell, because the lattice spans every sprite it was built from.
      return cells.get(row * grid.columns + column) ?? EMPTY_ARRAY;
    },
    sprites,
    grid,
    outside,
  };
}
