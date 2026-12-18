import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { isRectOverlapping } from "./sheet-picture";

/**
 * Why a slot cannot lie somewhere, for the feedback of a drag: past the sheet's whole cells, or over another slot. The
 * save's own check, `EquipmentSheetMoves`, decides; both are held to the same cases.
 *
 * @param sprites - Every item of the sheet, lying where it is placed now.
 * @param sections - The items of the slot.
 * @param to - Where it would lie, in cells.
 * @param columns - Whole cells the sheet has across.
 * @param rows - Whole cells the sheet has down.
 * @returns The reason, or null where it can lie there.
 */
export function findSlotRefusal(
  sprites: ReadonlyArray<EquipmentSprite>,
  sections: ReadonlyArray<string>,
  to: Rect<number>,
  columns: number,
  rows: number
): Nullable<string> {
  if (to.x < 0 || to.y < 0 || to.x + to.width > columns || to.y + to.height > rows) {
    return "It would lie off the sheet";
  }

  const covered: Maybe<EquipmentSprite> = sprites.find(
    (it: EquipmentSprite) => !sections.includes(it.section) && isRectOverlapping(it.cells, to)
  );

  return covered ? `It would lie over ${covered.section}` : null;
}
