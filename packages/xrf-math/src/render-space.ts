import { IHeadingPitch, toDirection, toHeadingPitch } from "#/heading-pitch";
import { IPoint3 } from "#/point";
import { TVector3 } from "#/vector";
import { wrap } from "#/wrap";

/**
 * Converts a vector between engine and renderer space by negating `z`. The conversion is its own inverse.
 *
 * @param vector - Vector in either space.
 * @returns The vector in the other space.
 */
function toRendererVector(vector: TVector3): TVector3 {
  const [x, y, z] = vector;

  // Zero stays positive, so a readout never shows `-0.0`.
  return [x, y, z === 0 ? 0 : -z];
}

/**
 * Converts a point from renderer space to engine space.
 *
 * @param point - Point in renderer space.
 * @returns The point in engine space.
 */
export function toXraySpace(point: IPoint3): IPoint3 {
  const [x, y, z] = toRendererVector([point.x, point.y, point.z]);

  return { x, y, z };
}

/**
 * Converts a point from engine space to renderer space, the inverse of {@link toXraySpace}.
 *
 * @param point - Point in engine space.
 * @returns The point in renderer space.
 */
export function toRendererSpace(point: IPoint3): IPoint3 {
  const [x, y, z] = toRendererVector([point.x, point.y, point.z]);

  return { x, y, z };
}

/**
 * Reads the engine heading and pitch of a renderer-space direction, as `Fvector::getHP` does.
 *
 * @param direction - Direction in renderer space, of any length.
 * @returns The angles in radians, with the heading in `[0, 2pi)`.
 */
export function toXrayHeading(direction: IPoint3): IHeadingPitch {
  const { x, y, z } = toXraySpace(direction);
  const { heading, pitch } = toHeadingPitch([x, y, z]);

  return { heading: wrap(heading, Math.PI * 2), pitch };
}

/**
 * Builds a renderer-space direction from an engine heading and pitch, the inverse of {@link toXrayHeading}.
 *
 * @param heading - Engine heading and pitch, in radians.
 * @returns The direction, of length one, in renderer space.
 */
export function toRendererFacing(heading: IHeadingPitch): IPoint3 {
  const [x, y, z] = toDirection(heading);

  return toRendererSpace({ x, y, z });
}
