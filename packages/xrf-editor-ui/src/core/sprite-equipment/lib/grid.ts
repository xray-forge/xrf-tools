import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { TEquipmentCell } from "@/core/sprite-equipment/lib/equipment";

/**
 * Cell lattice of a sheet.
 */
export interface IEquipmentGrid {
  /** Cell side in sheet pixels. */
  size: number;
  /** Columns of the lattice, covering the sheet and every declared rectangle. */
  columns: number;
  /** Rows of the lattice. */
  rows: number;
  /** Columns the image reaches into. A cell at or past this is outside the sheet. */
  sheetColumns: number;
  /** Rows the image reaches into. */
  sheetRows: number;
  /** Image width in pixels. */
  sheetWidth: number;
  /** Image height in pixels. */
  sheetHeight: number;
}

/**
 * Builds the lattice of a sheet and the rectangles declared on it.
 *
 * @param width - Sheet width in pixels.
 * @param height - Sheet height in pixels.
 * @param size - Cell side in pixels.
 * @param sprites - Rectangles the configuration declares, measured in cells.
 * @returns The lattice, spanning the image and every rectangle.
 */
export function toEquipmentGrid(
  width: number,
  height: number,
  size: number,
  sprites: ReadonlyArray<EquipmentSprite>
): IEquipmentGrid {
  // Rounded up, because a partly covered cell can still be picked. Rounding down would drop the last row of 50 pixel
  // cells on a 4096 pixel sheet, which 82 rows overrun by four pixels.
  const sheetColumns: number = size > 0 ? Math.ceil(width / size) : 0;
  const sheetRows: number = size > 0 ? Math.ceil(height / size) : 0;

  let columns: number = sheetColumns;
  let rows: number = sheetRows;

  for (const { cells } of sprites) {
    columns = Math.max(columns, cells.x + cells.width);
    rows = Math.max(rows, cells.y + cells.height);
  }

  return { columns, rows, sheetColumns, sheetHeight: height, sheetRows, sheetWidth: width, size };
}

/**
 * Converts a cell to sheet pixels.
 *
 * @param grid - Lattice the cell belongs to.
 * @param cell - Cell as `[row, column]`.
 * @returns Its rectangle in sheet pixels.
 */
export function toCellRect(grid: IEquipmentGrid, cell: TEquipmentCell): Rect<number> {
  const [row, column] = cell;

  return { x: column * grid.size, y: row * grid.size, width: grid.size, height: grid.size };
}

/**
 * Converts a rectangle of cells to sheet pixels.
 *
 * @param cellSize - Cell side in sheet pixels.
 * @param cells - Rectangle in cells.
 * @returns Its rectangle in sheet pixels.
 */
export function toSheetRect(cellSize: number, cells: Rect<number>): Rect<number> {
  return {
    x: cells.x * cellSize,
    y: cells.y * cellSize,
    width: cells.width * cellSize,
    height: cells.height * cellSize,
  };
}

/**
 * Returns the parts of the lattice outside the image.
 *
 * @param grid - Lattice to measure.
 * @returns Disjoint rectangles in sheet pixels.
 */
export function toOutsideSheetRects(grid: IEquipmentGrid): Array<Rect<number>> {
  // Measured from the image's edge rather than the last cell boundary, because the image may end within a cell.
  const { sheetWidth, sheetHeight } = grid;
  const width: number = grid.columns * grid.size;
  const height: number = grid.rows * grid.size;

  const rects: Array<Rect<number>> = [];

  if (width > sheetWidth) {
    rects.push({ x: sheetWidth, y: 0, width: width - sheetWidth, height });
  }

  if (height > sheetHeight) {
    rects.push({ x: 0, y: sheetHeight, width: sheetWidth, height: height - sheetHeight });
  }

  return rects;
}

/**
 * Finds the cell at a point of the sheet.
 *
 * @param grid - Lattice of the sheet.
 * @param x - Horizontal position in sheet pixels.
 * @param y - Vertical position in sheet pixels.
 * @returns The cell, or null when the point is outside the lattice.
 */
export function toCellAt(grid: IEquipmentGrid, x: number, y: number): Nullable<TEquipmentCell> {
  if (grid.size <= 0 || x < 0 || y < 0) {
    return null;
  }

  const column: number = Math.floor(x / grid.size);
  const row: number = Math.floor(y / grid.size);

  return column < grid.columns && row < grid.rows ? [row, column] : null;
}

/**
 * Returns whether the lattice contains a cell.
 *
 * @param grid - Lattice to check against.
 * @param cell - Cell as `[row, column]`.
 */
export function isCellWithin(grid: IEquipmentGrid, cell: TEquipmentCell): boolean {
  const [row, column] = cell;

  return row >= 0 && column >= 0 && row < grid.rows && column < grid.columns;
}

/**
 * Returns whether any part of a declared rectangle is outside the image.
 *
 * @param grid - Lattice the rectangle is measured against.
 * @param cells - Rectangle in cells.
 */
export function isOutsideSheet(grid: IEquipmentGrid, cells: Rect<number>): boolean {
  return cells.x + cells.width > grid.sheetColumns || cells.y + cells.height > grid.sheetRows;
}

/**
 * Returns whether a rectangle covers a cell.
 *
 * @param cells - Rectangle in cells.
 * @param cell - Cell as `[row, column]`.
 */
export function isCellInRect(cells: Rect<number>, cell: TEquipmentCell): boolean {
  const [row, column]: TEquipmentCell = cell;

  return column >= cells.x && column < cells.x + cells.width && row >= cells.y && row < cells.y + cells.height;
}

/**
 * Returns whether two cells are the same, compared by value; two nulls are the same.
 *
 * Each lookup creates a new tuple, so comparing by identity would re-render on every pointer move within a cell.
 *
 * @param first - Cell, or null.
 * @param second - Cell, or null.
 */
export function isSameCell(first: Nullable<TEquipmentCell>, second: Nullable<TEquipmentCell>): boolean {
  return first === second || (first !== null && second !== null && first[0] === second[0] && first[1] === second[1]);
}
