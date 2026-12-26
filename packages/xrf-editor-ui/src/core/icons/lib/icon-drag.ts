import { clamp, toDegrees, toRadians, wrap } from "@xrf/math";

import { ICON_LIMITS, IIconSettings, TIconLight } from "@/core/icons/lib/icon-settings";

/**
 * Turn of the model, in degrees per CSS pixel dragged.
 */
const TURN_SPEED: number = 0.4;

/**
 * Drag that moves the key light from the viewer's eye to the picture's edge, in CSS pixels.
 */
const LIGHT_REACH: number = 240;

/**
 * Rounds an angle to whole degrees and wraps it within half a turn either way.
 */
function toHalfTurn(degrees: number): number {
  return Math.round(wrap(degrees + 180, 360) - 180);
}

/**
 * Turns the model with the pointer, so its near side follows the drag.
 *
 * @param from - Settings the drag began with.
 * @param x - Css pixels dragged to the right.
 * @param y - Css pixels dragged down.
 * @returns The new yaw and pitch.
 */
export function dragIconTurn(from: IIconSettings, x: number, y: number): Pick<IIconSettings, "pitch" | "yaw"> {
  const { max, min } = ICON_LIMITS.pitch;

  return {
    pitch: Math.round(clamp(from.pitch + y * TURN_SPEED, min, max)),
    yaw: toHalfTurn(from.yaw - x * TURN_SPEED),
  };
}

/**
 * Moves a light over the half sphere in front of the model with the pointer.
 *
 * The middle of the picture is the viewer's eye, and its edge is level with the picture. A light behind the model
 * starts from the edge.
 *
 * @param from - Light the drag began with.
 * @param x - Css pixels dragged to the right.
 * @param y - Css pixels dragged down.
 * @returns The moved light.
 */
export function dragIconLight(from: TIconLight, x: number, y: number): TIconLight {
  const angle: number = toRadians(from.angle);
  const reach: number = Math.cos(toRadians(Math.max(from.elevation, 0)));
  const across: number = Math.cos(angle) * reach + x / LIGHT_REACH;
  const up: number = Math.sin(angle) * reach - y / LIGHT_REACH;

  return {
    ...from,
    angle: toHalfTurn(toDegrees(Math.atan2(up, across))),
    elevation: Math.round(toDegrees(Math.acos(Math.min(Math.hypot(across, up), 1)))),
  };
}
