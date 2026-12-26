import { LevelStart } from "@xrf/ipc/types/xrf-level-source";
import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { IPoint3, toPoint3 } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";

/**
 * Camera position and target, in renderer space.
 */
export interface ILevelViewpoint {
  position: IPoint3;
  target: IPoint3;
}

/**
 * Distance to the target, as a fraction of the level's longer side.
 */
const LOOK_AHEAD: number = 0.25;

/**
 * Shortest distance to the target, so a level without an extent still gives a direction.
 */
const MINIMUM_LOOK: number = 1;

/**
 * Returns the first viewpoint of a level.
 *
 * Without a start, the camera stands in the middle of the level and faces along its longer side.
 *
 * @param bounds - Measured extent of the level, or null when it reports none.
 * @param start - Place where the game puts the player, or null when the level names none.
 * @returns The viewpoint, in renderer space.
 */
export function toLevelStartViewpoint(
  bounds: Maybe<VisualBounds>,
  start: Nullable<LevelStart> = null
): ILevelViewpoint {
  if (start) {
    const position: IPoint3 = toPoint3(start.position);
    const direction: IPoint3 = toPoint3(start.direction);

    return {
      position,
      target: { x: position.x + direction.x, y: position.y + direction.y, z: position.z + direction.z },
    };
  }

  const minimum: IPoint3 = toPoint3(bounds?.boundingBox.min);
  const maximum: IPoint3 = toPoint3(bounds?.boundingBox.max);

  const position: IPoint3 = {
    x: (minimum.x + maximum.x) / 2,
    y: (minimum.y + maximum.y) / 2,
    z: (minimum.z + maximum.z) / 2,
  };

  const across: number = Math.abs(maximum.x - minimum.x);
  const along: number = Math.abs(maximum.z - minimum.z);
  // Faces along the longer side, level with the horizon, so most of the level is in view. The distance is never zero: a
  // camera that looks at its own position keeps its previous direction.
  const ahead: number = Math.max(Math.max(across, along) * LOOK_AHEAD, MINIMUM_LOOK);

  return {
    position,
    target: across >= along ? { ...position, x: position.x + ahead } : { ...position, z: position.z - ahead },
  };
}
