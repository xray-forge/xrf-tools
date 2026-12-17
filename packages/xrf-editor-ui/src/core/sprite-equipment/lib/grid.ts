import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { TEquipmentCell } from "@/core/sprite-equipment/lib/equipment";

/** The cell lattice a sheet is read through. */
export interface IEquipmentGrid {
  /** Cell side in sheet pixels. */
  size: number;
  /** Columns the lattice spans, covering the sheet and everything the configuration claims. */
  columns: number;
  /** Rows the lattice spans. */
  rows: number;
  /** Columns the image reaches into. A cell at or past this is outside the sheet. */
  sheetColumns: number;
  /** Rows the image reaches into. */
  sheetRows: number;
  /** Width of the image itself, in sheet pixels. */
  sheetWidth: number;
  /** Height of the image itself, in sheet pixels. */
  sheetHeight: number;
}

/**
 * Builds the lattice for one sheet and the rectangles claimed on it.
 *
 * @param width - Sheet width in pixels.
 * @param height - Sheet height in pixels.
 * @param size - Cell side in pixels.
 * @param sprites - Rectangles the configuration declares, measured in cells.
 * @returns The lattice, spanning the image and every claimed rectangle.
 */
export function toEquipmentGrid(
  width: number,
  height: number,
  size: number,
  sprites: ReadonlyArray<EquipmentSprite>
): IEquipmentGrid {
  // A partly covered cell is still a cell someone can point at, so the image rounds up rather than down. Flooring
  // would drop a last row of fifty pixel cells on a 4096 pixel sheet, which eighty-two of them overrun by four.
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
 * Where a cell sits on the sheet.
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
 * Where a rectangle of cells sits on the sheet.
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
 * The parts of the lattice no image covers.
 *
 * @param grid - Lattice to measure.
 * @returns Rectangles in sheet pixels, in no particular order.
 */
export function toOutsideSheetRects(grid: IEquipmentGrid): Array<Rect<number>> {
  // The picture's own edge, not the last cell boundary. A sheet whose width is not a whole number of cells ends part
  // way through one, and the remainder of that cell is as uncovered as the columns past it.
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
 * Which cell a point on the sheet falls in.
 *
 * @param grid - Lattice to read the point through.
 * @param x - Horizontal position in sheet pixels.
 * @param y - Vertical position in sheet pixels.
 * @returns The cell, or null when the point falls outside the lattice entirely.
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
 * Whether a cell is one this lattice has at all.
 *
 * @param grid - Lattice to check against.
 * @param cell - Cell as `[row, column]`.
 * @returns Whether the lattice spans it.
 */
export function isCellWithin(grid: IEquipmentGrid, cell: TEquipmentCell): boolean {
  const [row, column] = cell;

  return row >= 0 && column >= 0 && row < grid.rows && column < grid.columns;
}

/**
 * Whether a declared rectangle leaves the image.
 *
 * @param grid - Lattice the rectangle is measured against.
 * @param cells - Rectangle in cells.
 * @returns Whether any part of it falls outside the sheet.
 */
export function isOutsideSheet(grid: IEquipmentGrid, cells: Rect<number>): boolean {
  return cells.x + cells.width > grid.sheetColumns || cells.y + cells.height > grid.sheetRows;
}

/**
 * @param cells - Rectangle in cells.
 * @param cell - Cell to look for.
 * @returns Whether the rectangle covers the cell.
 */
export function isCellInRect(cells: Rect<number>, cell: TEquipmentCell): boolean {
  const [row, column]: TEquipmentCell = cell;

  return column >= cells.x && column < cells.x + cells.width && row >= cells.y && row < cells.y + cells.height;
}

/**
 * Whether two cells name the same place.
 *
 * Cells are tuples built fresh on every lookup, so a consumer holding one in state compares by value or re-renders on
 * every pointer move across one cell.
 *
 * @param first - A cell, or nothing.
 * @param second - A cell, or nothing.
 * @returns Whether both name the same cell, including both being nothing.
 */
export function isSameCell(first: Nullable<TEquipmentCell>, second: Nullable<TEquipmentCell>): boolean {
  return first === second || (first !== null && second !== null && first[0] === second[0] && first[1] === second[1]);
}
