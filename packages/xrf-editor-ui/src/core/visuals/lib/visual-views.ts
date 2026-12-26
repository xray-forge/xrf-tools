import { Sphere, Vector3d } from "@xrf/ipc/types/xrf-math";
import { VisualBone, VisualBounds, VisualDescription, VisualDrawRange, VisualSubmesh } from "@xrf/ipc/types/xrf-visual";
import { saturate } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { IRenderSurfaceDraw, OPAQUE_RENDER_SURFACE_DRAW } from "@/core/render/lib/surface/render-surface-draw";

/**
 * Bounding sphere a camera is fitted to.
 */
export interface IVisualCameraFit {
  center: [number, number, number];
  radius: number;
}

/**
 * Drawable index range of a submesh at one detail level.
 */
export interface IVisualSubmeshLevel {
  start: number;
  count: number;
  triangleCount: number;
}

/**
 * Label, detail levels and surface of one submesh.
 */
export interface IVisualSubmeshViews {
  index: number;
  label: string;
  /** Detail levels, finest first and never empty. */
  levels: Array<IVisualSubmeshLevel>;
  /** Way the submesh's shader draws it, including whether it reads alpha. */
  surface: IRenderSurfaceDraw;
}

/**
 * Model data for the viewer's controls and readouts; the renderer reads the geometry itself.
 */
export interface IVisualModelViews {
  submeshes: Array<IVisualSubmeshViews>;
  fit: IVisualCameraFit;
  /** Whether any bone and its parent both have a bind pose, so a skeleton can be drawn. */
  hasSkeleton: boolean;
  vertexCount: number;
  /** Number of detail levels in the longest collapse chain. */
  levelCount: number;
}

/**
 * Radius used when the model has no usable bounds.
 */
const FALLBACK_FIT_RADIUS: number = 1;

/**
 * Reads a coordinate triple.
 *
 * @param vector - Coordinates from the backend, null where not finite.
 * @returns Coordinates, or `null` when any is missing or not finite.
 */
function toFiniteTriple(vector: Vector3d): Nullable<[number, number, number]> {
  const { x, y, z } = vector;

  if (x === null || y === null || z === null) {
    return null;
  }

  return Number.isFinite(x) && Number.isFinite(y) && Number.isFinite(z) ? [x, y, z] : null;
}

/**
 * Converts a measured sphere to a camera fit.
 *
 * @param sphere - Sphere the backend measured.
 * @returns Camera fit, or null when the sphere is not finite or has no radius.
 */
export function toVisualCameraFit(sphere: Sphere): Nullable<IVisualCameraFit> {
  const center: Nullable<[number, number, number]> = toFiniteTriple(sphere.center);
  const { radius } = sphere;

  return center && radius !== null && Number.isFinite(radius) && radius > 0 ? { center, radius } : null;
}

/**
 * Creates the camera fit of a model from its computed bounds, or from its declared ones when there are none.
 *
 * @param description - Description of the model.
 * @returns Camera fit, with the origin and a radius of 1 in place of unusable values.
 */
export function createVisualCameraFit(description: VisualDescription): IVisualCameraFit {
  const bounds: Nullable<VisualBounds> = description.computedBounds ?? description.declaredBounds ?? null;
  const center: Nullable<[number, number, number]> = bounds ? toFiniteTriple(bounds.boundingSphere.center) : null;
  const radius: Nullable<number> = bounds?.boundingSphere.radius ?? null;

  return {
    center: center ?? [0, 0, 0],
    radius: radius !== null && Number.isFinite(radius) && radius > 0 ? radius : FALLBACK_FIT_RADIUS,
  };
}

/**
 * Creates the views of a model for the viewer's controls and readouts. Skipped submeshes are left out.
 *
 * @param description - Description of the model.
 * @param surfaces - Surface per submesh index, from `createVisualSurfaces`. A submesh without one is drawn opaque.
 */
export function createVisualViews(
  description: VisualDescription,
  surfaces: ReadonlyMap<number, IRenderSurfaceDraw> = new Map()
): IVisualModelViews {
  const submeshes: Array<IVisualSubmeshViews> = [];

  let vertexCount: number = 0;
  let levelCount: number = 0;

  for (const submesh of description.submeshes as Array<VisualSubmesh>) {
    if (submesh.content.kind !== "packed") {
      continue;
    }

    const { geometry } = submesh.content;
    const levels: Array<IVisualSubmeshLevel> = geometry.detailLevels.map((range: VisualDrawRange) => ({
      start: range.start,
      count: range.count,
      triangleCount: range.count / 3,
    }));

    vertexCount += geometry.vertexCount;
    levelCount = Math.max(levelCount, levels.length);

    submeshes.push({
      index: submesh.index,
      label: submesh.textureName ?? `submesh ${submesh.index}`,
      levels,
      surface: surfaces.get(submesh.index) ?? OPAQUE_RENDER_SURFACE_DRAW,
    });
  }

  return {
    submeshes,
    fit: createVisualCameraFit(description),
    hasSkeleton: description.bones.some(
      (bone: VisualBone) =>
        bone.bindTransform && bone.parentIndex !== null && description.bones[bone.parentIndex]?.bindTransform
    ),
    vertexCount,
    levelCount,
  };
}

/**
 * Returns the detail level of a submesh at a position in its collapse chain.
 *
 * @param submesh - Submesh to draw.
 * @param detail - Position in the chain, from 0 for full detail to 1 for the coarsest level.
 */
export function getVisualSubmeshLevel(submesh: IVisualSubmeshViews, detail: number): IVisualSubmeshLevel {
  const coarsest: number = submesh.levels.length - 1;

  return submesh.levels[Math.round(saturate(detail) * coarsest)];
}

/**
 * Counts the triangles a model draws at a detail setting.
 *
 * @param model - Views of the model.
 * @param detail - Position in each collapse chain, from 0 for full detail to 1 for the coarsest level.
 */
export function countVisualTriangles(model: IVisualModelViews, detail: number): number {
  return model.submeshes.reduce(
    (total: number, submesh: IVisualSubmeshViews) => total + getVisualSubmeshLevel(submesh, detail).triangleCount,
    0
  );
}
