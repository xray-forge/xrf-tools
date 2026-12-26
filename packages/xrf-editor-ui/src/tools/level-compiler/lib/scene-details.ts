import { getPathSeparator } from "@xrf/path";

/**
 * Part file of the detail object tool, which the build writes `build.details` from.
 */
const DETAILS_PART_FILE_NAME: string = "detail_object.part";

/**
 * Returns the path of a scene's details part, in the parts directory named after its `.level`.
 *
 * The build writes `build.details` only from this file, so a scene without it has no details to light.
 *
 * @param scenePath - `.level` file of the scene.
 * @returns Path of the part file.
 */
export function getSceneDetailsPart(scenePath: string): string {
  return [scenePath.replace(/\.level$/i, ""), DETAILS_PART_FILE_NAME].join(getPathSeparator(scenePath));
}
