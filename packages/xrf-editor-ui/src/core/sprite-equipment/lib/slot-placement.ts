import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSheetSize, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { isRectOverlapping, isSameRect } from "./sheet-picture";

/**
 * Why items cannot lie somewhere, for the feedback of a drag: past the sheet's whole cells, or over another slot. Items
 * of one slot as read may lie together again, where others of it went or back where it is read, as that is one move.
 * The save's own check, `EquipmentSheetMoves`, decides; both are held to the same cases.
 *
 * @param sprites - Every item of the sheet, lying where it is placed now.
 * @param read - The cells each item's configs lay it in, by section.
 * @param sections - The items moved, of one slot as read.
 * @param to - Where they would lie, in cells.
 * @param columns - Whole cells the sheet has across.
 * @param rows - Whole cells the sheet has down.
 * @returns The reason, or null where they can lie there.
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
 * The cells nearest to where items lie that they can lie in by themselves, to give items sharing a slot one of their
 * own: as large as theirs, on the sheet, and over no other slot, the one they leave included. Nearest by the distance
 * between corners, the upper and then the left of two as near.
 *
 * @param sprites - Every item of the sheet, lying where it is placed now.
 * @param sections - The items to lay.
 * @param from - Where they lie.
 * @param columns - Whole cells the sheet has across.
 * @param rows - Whole cells the sheet has down.
 * @returns The cells, or null where no cells are free for them.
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
 * Why a sheet cannot be sized so, for the grid's controls: it would have no cells, or an item lying on it would lie in
 * cells it loses. It grows and shrinks from its top left. An item already off it never stops it growing, as that is how
 * it comes back on; the save refuses one still off it (`EquipmentSheetMoves`).
 *
 * @param sprites - Every item of the sheet, lying where it is placed now.
 * @param from - Whole cells it has.
 * @param to - Whole cells it would have.
 * @returns The reason, or null where it can.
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
