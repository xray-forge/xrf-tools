import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { VisualSubmesh } from "@xrf/ipc/types/xrf-visual";

import { getRenderSurfaceDraw, IRenderSurfaceDraw } from "@/core/render/lib/surface/render-surface-draw";

/**
 * Maps each submesh index to the way its surface is drawn.
 *
 * @param submeshes - Submeshes, in the model's order.
 * @param surfaces - Surfaces of the submeshes, in the same order.
 */
export function createVisualSurfaces(
  submeshes: Array<VisualSubmesh>,
  surfaces: ReadonlyArray<XraySurfaceDescriptor> = []
): Map<number, IRenderSurfaceDraw> {
  return new Map(
    submeshes.map((submesh: VisualSubmesh, position: number) => [
      submesh.index,
      getRenderSurfaceDraw(surfaces, position),
    ])
  );
}
