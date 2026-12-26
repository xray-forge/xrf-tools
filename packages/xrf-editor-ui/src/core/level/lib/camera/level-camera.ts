import { formatDegrees } from "@xrf/format";
import { IHeadingPitch, IPoint3, toDegrees } from "@xrf/math";

/**
 * Camera position and facing, in the coordinates of the level's data.
 */
export interface ILevelCamera extends IHeadingPitch {
  position: IPoint3;
}

/**
 * Formats the camera position, in the engine's axis order.
 */
export function formatLevelPosition(camera: ILevelCamera): string {
  return formatLevelPoint(camera.position);
}

/**
 * Formats a point as the camera readout does, with one decimal per axis.
 *
 * @param point - Point in the coordinates of the level's data.
 */
export function formatLevelPoint(point: IPoint3): string {
  return `x ${point.x.toFixed(1)} y ${point.y.toFixed(1)} z ${point.z.toFixed(1)}`;
}

/**
 * Formats the camera's heading and pitch in degrees, as the engine states a direction.
 */
export function formatLevelFacing(camera: ILevelCamera): string {
  return `h ${formatDegrees(toDegrees(camera.heading), 1)} p ${formatDegrees(toDegrees(camera.pitch), 1)}`;
}
