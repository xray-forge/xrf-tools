import { WorldCameraPose } from "@xrf/ipc/types/xrf-world";
import { toXrayHeading, toXraySpace } from "@xrf/math";

import { ILevelCamera } from "@/core/level/lib/camera/level-camera";

/**
 * Converts the renderer's camera pose to the level's coordinates.
 *
 * @param pose - Camera position and target, in renderer space.
 * @returns Position and facing, in the level's own coordinates.
 */
export function toLevelCameraReading(pose: WorldCameraPose): ILevelCamera {
  const [x = 0, y = 0, z = 0] = pose.position.map((value) => value ?? 0);
  const [tx = 0, ty = 0, tz = 0] = pose.target.map((value) => value ?? 0);

  return { ...toXrayHeading({ x: tx - x, y: ty - y, z: tz - z }), position: toXraySpace({ x, y, z }) };
}
