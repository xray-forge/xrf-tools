import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSheetSize, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { isRectOverlapping, isSameRect } from "./sheet-picture";

/**
 * Finds why items cannot be placed somewhere: past the sheet's whole cells, or over another slot.
 *
 * Items read from one slot may be placed together again, because that is one move. It only gives feedback during a
 * drag: the save's own check, `EquipmentSheetMoves`, decides, and tests hold both to the same cases.
 *
 * @param sprites - Every item of the sheet, at its current cells.
 * @param read - Cells each item's configs place it in, by section.
 * @param sections - Moved items, all read from one slot.
 * @param to - Target cells.
 * @param columns - Whole cells across the sheet.
 * @param rows - Whole cells down the sheet.
 * @returns The reason, or null when they can be placed there.
 */
export function findSlotRefusal(
  sprites: ReadonlyArray<EquipmentSprite>,
  read: ReadonlyMap<string, Rect<number>>,
  sections: ReadonlyArray<string>,
  to: Rect<number>,
  columns: number,
  rows: number
): Nullable<string> {
  if (isOffSheet(to, columns, rows)) {
    return "It would lie off the sheet";
  }

  const from: Maybe<Rect<number>> = read.get(sections[0]);
  const covered: Maybe<EquipmentSprite> = sprites.find((it: EquipmentSprite) => {
    const other: Maybe<Rect<number>> = read.get(it.section);
    const isJoined: boolean = Boolean(from && other && isSameRect(it.cells, to) && isSameRect(other, from));

    return !sections.includes(it.section) && isRectOverlapping(it.cells, to) && !isJoined;
  });

  return covered ? `It would lie over ${covered.section}` : null;
}

/**
 * Finds the nearest free cells for items that share a slot, to give them a separate one.
 *
 * The cells are as large as the current ones, on the sheet, and overlap no other item, including those staying in the
 * slot. Distance is measured between corners; of two equally near, the upper and then the left wins.
 *
 * @param sprites - Every item of the sheet, at its current cells.
 * @param sections - Items to place.
 * @param from - Current cells of the items.
 * @param columns - Whole cells across the sheet.
 * @param rows - Whole cells down the sheet.
 * @returns The cells, or null when none are free.
 */
export function findFreeSlotPlace(
  sprites: ReadonlyArray<EquipmentSprite>,
  sections: ReadonlyArray<string>,
  from: Rect<number>,
  columns: number,
  rows: number
): Nullable<Rect<number>> {
  let nearest: Nullable<Rect<number>> = null;
  let nearestDistance: number = Infinity;

  for (let y: number = 0; y + from.height <= rows; y += 1) {
    for (let x: number = 0; x + from.width <= columns; x += 1) {
      const distance: number = (x - from.x) ** 2 + (y - from.y) ** 2;
      const to: Rect<number> = { ...from, x, y };

      if (
        distance < nearestDistance &&
        !sprites.some((it: EquipmentSprite) => !sections.includes(it.section) && isRectOverlapping(it.cells, to))
      ) {
        nearest = to;
        nearestDistance = distance;
      }
    }
  }

  return nearest;
}

/**
 * Finds why a sheet cannot be resized: it would have no cells, or an item on it would lose its cells.
 *
 * The sheet grows and shrinks from its top left. An item already off the sheet does not block resizing, because growing
 * can bring it back on; the save refuses one still off it (`EquipmentSheetMoves`).
 *
 * @param sprites - Every item of the sheet, at its current cells.
 * @param from - Current size in whole cells.
 * @param to - New size in whole cells.
 * @returns The reason, or null when it can be resized.
 */
export function findSheetSizeRefusal(
  sprites: ReadonlyArray<EquipmentSprite>,
  from: EquipmentSheetSize,
  to: EquipmentSheetSize
): Nullable<string> {
  if (to.columns < 1 || to.rows < 1) {
    return "A sheet has a cell at least";
  }

  const cut: Maybe<EquipmentSprite> = sprites.find(
    (it: EquipmentSprite) => !isOffSheet(it.cells, from.columns, from.rows) && isOffSheet(it.cells, to.columns, to.rows)
  );

  return cut ? `${cut.section} lies in the cells it would lose` : null;
}

function isOffSheet(cells: Rect<number>, columns: number, rows: number): boolean {
  return cells.x < 0 || cells.y < 0 || cells.x + cells.width > columns || cells.y + cells.height > rows;
}
