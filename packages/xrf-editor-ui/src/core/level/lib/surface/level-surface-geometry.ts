import { formatCount } from "@xrf/format";
import { WorldSurfaceGeometry, WorldSurfaceSpan } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

/**
 * Range of the base texture coordinates.
 */
export interface ILevelSurfaceSpan {
  uMin: number;
  uMax: number;
  vMin: number;
  vMax: number;
}

/**
 * Geometry that one shader table entry draws across the resident sectors.
 */
export interface ILevelSurfaceGeometry {
  /** Number of drawables that use the entry. */
  drawables: number;
  triangles: number;
  /** Range over all drawables, or null when the geometry has no coordinates. */
  span: Nullable<ILevelSurfaceSpan>;
  /** Narrowest range of a single drawable, or null when the geometry has no coordinates. */
  narrowest: Nullable<ILevelSurfaceSpan>;
}

/**
 * Geometry of an entry that no resident sector draws.
 */
export const NO_LEVEL_SURFACE_GEOMETRY: ILevelSurfaceGeometry = {
  drawables: 0,
  narrowest: null,
  span: null,
  triangles: 0,
};

/**
 * Formats the drawables, the triangles and the average triangles per drawable.
 */
export function describeLevelSurfaceGeometry(geometry: ILevelSurfaceGeometry): string {
  if (!geometry.drawables) {
    return "nothing resident draws it";
  }

  const triangles: number = Math.round(geometry.triangles);
  const each: string = (triangles / geometry.drawables).toFixed(1);

  return `${formatCount(geometry.drawables)} drawables · ${formatCount(triangles)} triangles · ${each} each`;
}

/**
 * Formats the range of the base coordinates in both axes, or says there are none.
 */
export function describeLevelSurfaceSpan(span: Nullable<ILevelSurfaceSpan>): string {
  if (!span) {
    return "its geometry carries no base coordinate";
  }

  return `u ${span.uMin.toFixed(2)}..${span.uMax.toFixed(2)} · ` + `v ${span.vMin.toFixed(2)}..${span.vMax.toFixed(2)}`;
}

/**
 * Converts the renderer's geometry counts to a map keyed by shader id.
 */
export function toLevelSurfaceGeometry(measured: Array<WorldSurfaceGeometry>): Map<number, ILevelSurfaceGeometry> {
  return new Map(
    measured.map(({ shaderId, drawables, triangles, span, narrowest }: WorldSurfaceGeometry) => [
      shaderId,
      { drawables, narrowest: toLevelSurfaceSpan(narrowest), span: toLevelSurfaceSpan(span), triangles },
    ])
  );
}

function toLevelSurfaceSpan(span: Nullable<WorldSurfaceSpan>): Nullable<ILevelSurfaceSpan> {
  return span ? { uMax: span.uMax ?? 0, uMin: span.uMin ?? 0, vMax: span.vMax ?? 0, vMin: span.vMin ?? 0 } : null;
}
