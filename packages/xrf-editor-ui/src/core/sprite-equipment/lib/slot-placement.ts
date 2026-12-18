import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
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

      const isFree: boolean =
        !isOffSheet(to, columns, rows) &&
        !sprites.some((it: EquipmentSprite) => !sections.includes(it.section) && isRectOverlapping(it.cells, to));

      if (distance < nearestDistance && isFree) {
        nearest = to;
        nearestDistance = distance;
      }
    }
  }

  return nearest;
}

function isOffSheet(cells: Rect<number>, columns: number, rows: number): boolean {
  return cells.x < 0 || cells.y < 0 || cells.x + cells.width > columns || cells.y + cells.height > rows;
}
