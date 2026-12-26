import { formatCount } from "@xrf/format";
import { ArchiveLevelGeomDescription, ArchiveLevelGeomLayout } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes one vertex layout.
 *
 * @param layout - Layout to describe.
 * @returns Stride in bytes and number of elements.
 */
export function describeLayout(layout: ArchiveLevelGeomLayout): string {
  return `${layout.stride} bytes · ${layout.elements} ${layout.elements === 1 ? "element" : "elements"}`;
}

/**
 * Describes the amount of geometry that uses one layout.
 *
 * @param layout - Layout to describe.
 * @returns Buffer and vertex counts.
 */
export function describeLayoutShare(layout: ArchiveLevelGeomLayout): string {
  const buffers: string = `${layout.buffers} ${layout.buffers === 1 ? "buffer" : "buffers"}`;

  return `${buffers} · ${formatCount(layout.vertices)} vertices`;
}

/**
 * Describes the detail levels of a level's progressive meshes.
 *
 * @param description - Geometry to describe.
 * @returns Number of detail levels, or the reason there are none.
 */
export function describeProgressiveMeshes(description: ArchiveLevelGeomDescription): string {
  if (description.isDetail) {
    return "Detail geometry carries none: the renderer reads them from level.geom alone";
  }

  return description.progressiveMeshes
    ? `Over ${formatCount(description.detailLevels)} detail levels`
    : "Nothing on this level drops detail with distance";
}
