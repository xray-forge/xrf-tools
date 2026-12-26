import { formatHex, formatNumber } from "@xrf/format";
import { ArchiveBounds, ArchiveDetailModel } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

/**
 * Describes the unscaled size of a detail model.
 *
 * @param bounds - Extents of the mesh in metres, or null for a model without one.
 * @returns Width, height and depth in metres, or null without a mesh.
 */
export function describeModelBounds(bounds: Nullable<ArchiveBounds>): Nullable<string> {
  if (!bounds) {
    return null;
  }

  const width: string = formatNumber(bounds.width, 2);
  const height: string = formatNumber(bounds.height, 2);
  const depth: string = formatNumber(bounds.depth, 2);

  return `${width} × ${height} × ${depth} m`;
}

/**
 * Describes the scales a slot can plant a model at.
 *
 * @param model - Model to describe.
 * @returns Range of scales, or one value when both ends round to the same number.
 */
export function describeModelScale(model: ArchiveDetailModel): string {
  const minimum: string = formatNumber(model.minScale, 2);
  const maximum: string = formatNumber(model.maxScale, 2);

  return minimum === maximum ? minimum : `${minimum}–${maximum}`;
}

/**
 * Describes the size of a detail model's mesh.
 *
 * @param model - Model to describe.
 * @returns Triangle and vertex counts.
 */
export function describeModelMesh(model: ArchiveDetailModel): string {
  const triangles: string = `${model.triangles} ${model.triangles === 1 ? "triangle" : "triangles"}`;

  return `${triangles} over ${model.vertices} ${model.vertices === 1 ? "vertex" : "vertices"}`;
}

/**
 * Describes the mesh, the scale and the unusual flags of a detail model.
 *
 * @param model - Model to describe.
 * @returns Phrases in reading order.
 */
export function describeModelDetail(model: ArchiveDetailModel): string {
  const detail: Array<string> = [describeModelMesh(model), `scale ${describeModelScale(model)}`];

  // The renderer sways every detail object unless its flag forbids it, so only that case is shown.
  if (!model.isWaving) {
    detail.push("does not sway");
  }

  if (model.unnamedFlags) {
    detail.push(`unnamed bits ${formatHex(model.unnamedFlags)}`);
  }

  return detail.join(" · ");
}
