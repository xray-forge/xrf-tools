import { EPS_S } from "#/math-constants";

/**
 * Direction as the engine's `Fvector::getHP` and `Fvector::setHP` use it, in radians.
 */
export interface IHeadingPitch {
  /** Angle about the vertical, zero along `+z` and turning towards `-x`. */
  heading: number;
  /** Angle up from the horizontal. */
  pitch: number;
}

/**
 * Builds a direction from its angles, as `Fvector::setHP` does.
 *
 * @param angles - Heading and pitch, in radians.
 * @returns The direction, of length one, in engine space.
 */
export function toDirection(angles: IHeadingPitch): [number, number, number] {
  const { heading, pitch } = angles;

  return [-Math.cos(pitch) * Math.sin(heading), Math.sin(pitch), Math.cos(pitch) * Math.cos(heading)];
}

/**
 * Reads the angles of a direction, as `Fvector::getHP` does.
 *
 * @param direction - Direction in engine space, of any length.
 * @returns The angles, with the heading in `(-pi, pi]`, or zero for a direction straight up or down.
 */
export function toHeadingPitch(direction: readonly [number, number, number]): IHeadingPitch {
  const [x, y, z] = direction;
  const flat: number = Math.hypot(x, z);

  return {
    heading: Math.abs(x) < EPS_S && Math.abs(z) < EPS_S ? 0 : Math.atan2(-x, z),
    pitch: Math.atan2(y, flat),
  };
}
