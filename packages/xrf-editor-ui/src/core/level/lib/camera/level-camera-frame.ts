import { IPoint3, toDegrees, toDirection, toRadians, toSphereFitDistance, toXraySpace } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { ILevelGoTo } from "@/core/level/lib/camera/level-camera-goto";

/**
 * Scale of a framed sphere's radius, which leaves room around it.
 */
const FRAME_MARGIN: number = 1.25;

/**
 * Shortest framing distance in metres, so a small object does not fill the view.
 */
const FRAME_NEAREST: number = 2;

/**
 * Shallowest pitch of a framing camera, in radians.
 *
 * Framing a path or point on the ground from its own height would put the camera inside the terrain behind it.
 */
const FRAME_LEAST_DOWNWARD: number = toRadians(-20);

/**
 * Facing used before the camera has reported: along `+z`, at the shallowest framing pitch.
 */
const DEFAULT_FACING: Readonly<Pick<ILevelCamera, "heading" | "pitch">> = {
  heading: 0,
  pitch: FRAME_LEAST_DOWNWARD,
};

/**
 * Returns the place from which the camera frames a sphere, like Unreal's `F`.
 *
 * The heading is kept. The pitch is kept when it looks down at least 20 degrees, and set to that otherwise.
 *
 * @param camera - Current camera, or null before it has reported.
 * @param sphere - Sphere to frame, in renderer space.
 * @param sphere.center - Centre of the sphere.
 * @param sphere.radius - Radius in metres.
 * @param fieldOfView - Vertical field of view of the camera, in degrees.
 * @returns The place, in the readout's units.
 */
export function toLevelFramedGoTo(
  camera: Nullable<ILevelCamera>,
  sphere: { center: IPoint3; radius: number },
  fieldOfView: number
): ILevelGoTo {
  const facing: Pick<ILevelCamera, "heading" | "pitch"> = camera ?? DEFAULT_FACING;
  const heading: number = facing.heading;
  const pitch: number = Math.min(facing.pitch, FRAME_LEAST_DOWNWARD);
  const [x, y, z] = toDirection({ heading, pitch });
  const centre: IPoint3 = toXraySpace(sphere.center);
  const distance: number = Math.max(
    FRAME_NEAREST,
    toSphereFitDistance(sphere.radius, toRadians(fieldOfView), FRAME_MARGIN)
  );

  return {
    heading: toDegrees(heading),
    pitch: toDegrees(pitch),
    x: centre.x - x * distance,
    y: centre.y - y * distance,
    z: centre.z - z * distance,
  };
}
