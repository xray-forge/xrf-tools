import { clamp, toDegrees, toRadians, wrap } from "@xrf/math";

import {
  IVisualIconSettings,
  TVisualIconLight,
  VISUAL_ICON_LIMITS,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";

/** Degrees the model turns a css pixel dragged. */
const TURN_SPEED: number = 0.4;

/** Css pixels a drag takes the key light from the viewer's eye to the picture's edge. */
const LIGHT_REACH: number = 240;

/** @returns Whole degrees within half a turn either way. */
function toHalfTurn(degrees: number): number {
  return Math.round(wrap(degrees + 180, 360) - 180);
}

/**
 * Turns the model with the pointer, its near side following it.
 *
 * @param from - The settings the drag began with.
 * @param x - Css pixels dragged to the right since.
 * @param y - Css pixels dragged down since.
 * @returns The yaw and the pitch the drag leaves.
 */
export function dragVisualIconTurn(
  from: IVisualIconSettings,
  x: number,
  y: number
): Pick<IVisualIconSettings, "pitch" | "yaw"> {
  const { max, min } = VISUAL_ICON_LIMITS.pitch;

  return {
    pitch: Math.round(clamp(from.pitch + y * TURN_SPEED, min, max)),
    yaw: toHalfTurn(from.yaw - x * TURN_SPEED),
  };
}

/**
 * Moves a light over the half sphere before the model as though the pointer held it: the middle of the picture is the
 * viewer's eye, and its edge level with the picture. A light behind the model starts from the edge.
 *
 * @param from - The light the drag began with.
 * @param x - Css pixels dragged to the right since.
 * @param y - Css pixels dragged down since.
 * @returns The light where the drag leaves it.
 */
export function dragVisualIconLight(from: TVisualIconLight, x: number, y: number): TVisualIconLight {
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
