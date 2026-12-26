import { formatCount, formatNumber } from "@xrf/format";
import { ArchiveLevelSomDescription } from "@xrf/ipc/types/xrf-editor-archives";

import { NOTHING_TO_MEASURE } from "../ArchiveDescriptionPreview.utils";

/**
 * Describes the faces the sound renderer loads, which count a triangle that occludes both ways twice.
 *
 * @param description - Mesh to describe.
 * @returns Phrase for the two-sided triangles, or for a mesh without any.
 */
export function describeTwoSided(description: ArchiveLevelSomDescription): string {
  return description.twoSided
    ? `${formatCount(description.twoSided)} occlude both ways, which the loader doubles into ${formatCount(description.faces)} faces`
    : "Each occluding one way, so the loader takes them as they are";
}

/**
 * Describes the share of sound that passes through the mesh, where 1 muffles nothing.
 *
 * @param description - Mesh to describe.
 * @returns Lowest and highest factors, one factor when they round to the same number, or {@link NOTHING_TO_MEASURE} for
 *   an empty mesh.
 */
export function describeOcclusionRange(description: ArchiveLevelSomDescription): string {
  const { minimumOcclusion, maximumOcclusion } = description;

  if (minimumOcclusion === null || maximumOcclusion === null) {
    return NOTHING_TO_MEASURE;
  }

  const minimum: string = formatNumber(minimumOcclusion, 2);
  const maximum: string = formatNumber(maximumOcclusion, 2);

  return minimum === maximum ? minimum : `${minimum} to ${maximum}`;
}
