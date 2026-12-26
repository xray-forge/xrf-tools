import { formatCount } from "@xrf/format";
import { ArchiveLevelLightsGroup } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the content of one chunk.
 *
 * @param group - Chunk to describe.
 * @returns Light count, or a phrase for a chunk that does not hold lights.
 */
export function describeGroupContents(group: ArchiveLevelLightsGroup): string {
  if (!group.isLights) {
    return "Not a run of lights";
  }

  return `${formatCount(group.lights)} ${group.lights === 1 ? "light" : "lights"}`;
}

/**
 * Describes how the runtime uses one chunk.
 *
 * @param group - Chunk to describe.
 * @returns Number of point lights the runtime keeps, or the reason it does not read the chunk.
 */
export function describeGroupUse(group: ArchiveLevelLightsGroup): string {
  if (!group.isReadByEngine) {
    return "CLight_DB::LoadHemi opens no chunk but the header, so the runtime never reads this one";
  }

  return `Opened by CLight_DB::LoadHemi, which keeps the ${formatCount(group.point)} point ${group.point === 1 ? "one" : "ones"}`;
}
