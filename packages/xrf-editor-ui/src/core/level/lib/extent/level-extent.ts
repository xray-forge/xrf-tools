import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { IPoint3, toPoint3 } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Reach of an empty box, so a grid built from it still has a size.
 */
const EMPTY_REACH: number = 1;

/**
 * Extent of a level as a box.
 */
export interface ILevelBox {
  min: IPoint3;
  max: IPoint3;
  /** Whether nothing was measured, in which case no extent is drawn. */
  isEmpty: boolean;
}

/**
 * Converts measured bounds to a box.
 *
 * @param bounds - Measured bounds, or null for a level that reports none or for no level.
 * @returns The box, empty when nothing was measured.
 */
export function toLevelBox(bounds: Nullable<VisualBounds>): ILevelBox {
  if (!bounds) {
    return { isEmpty: true, max: { x: 0, y: 0, z: 0 }, min: { x: 0, y: 0, z: 0 } };
  }

  const { min, max } = bounds.boundingBox;

  const box: ILevelBox = {
    isEmpty: false,
    max: toPoint3(max),
    min: toPoint3(min),
  };

  box.isEmpty = box.max.x < box.min.x || box.max.y < box.min.y || box.max.z < box.min.z;

  return box;
}

/**
 * Returns the distance from a box's centre that covers it: half of its longer horizontal side.
 */
export function toBoxReach(box: ILevelBox): number {
  if (box.isEmpty) {
    return EMPTY_REACH;
  }

  return Math.max(box.max.x - box.min.x, box.max.z - box.min.z) / 2;
}

/**
 * Returns the distance from the origin to a box's furthest corner.
 *
 * Unlike {@link toBoxReach}, it depends on the box's place: a level can lie a kilometre from the origin.
 */
export function toOriginReach(box: ILevelBox): number {
  if (box.isEmpty) {
    return EMPTY_REACH;
  }

  return Math.max(Math.abs(box.min.x), Math.abs(box.max.x), Math.abs(box.min.z), Math.abs(box.max.z));
}

/**
 * Returns the middle of a box's floor, or the origin for an empty box.
 */
export function toBoxFloor(box: ILevelBox): IPoint3 {
  if (box.isEmpty) {
    return { x: 0, y: 0, z: 0 };
  }

  return { x: (box.min.x + box.max.x) / 2, y: box.min.y, z: (box.min.z + box.max.z) / 2 };
}
