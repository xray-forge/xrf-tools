import {
  EXraySurfaceDeclaration,
  EXraySurfaceDraw,
  XraySurfaceDeclaration,
  XraySurfaceDescriptor,
  XraySurfaceDraw,
} from "@xrf/ipc/types/xrf-material-xray-import";
import { assertExhaustive, Maybe, Nullable } from "@xrf/types";

import { ERenderDraw } from "@/core/render/lib/surface/render-draw";

/**
 * Way the renderer draws a surface, resolved from its shader.
 */
export interface IRenderSurfaceDraw {
  draw: ERenderDraw;
  /** Whether the scene's light reaches it, false only for a scripted blended pass. */
  isLit: boolean;
}

/**
 * Draw of a surface without a resolved shader: opaque and lit, as the plain base shader.
 */
export const OPAQUE_RENDER_SURFACE_DRAW: IRenderSurfaceDraw = { draw: ERenderDraw.OPAQUE, isLit: true };

/**
 * Returns how the renderer draws a surface.
 *
 * @param descriptor - Surface as the backend resolved it, or null for the opaque draw.
 */
export function toRenderSurfaceDraw(descriptor: Nullable<XraySurfaceDescriptor>): IRenderSurfaceDraw {
  const draw: Nullable<XraySurfaceDraw> = descriptor?.draw ?? null;
  const isLit: boolean = isLitSurface(descriptor);

  if (!draw) {
    return { ...OPAQUE_RENDER_SURFACE_DRAW, isLit };
  }

  const rendererDraw: ERenderDraw = toRenderDraw(draw);

  // Water is lit by its own programs, regardless of its blend.
  return { draw: rendererDraw, isLit: rendererDraw === ERenderDraw.WATER || isLit };
}

/**
 * Converts the backend's draw to the renderer's.
 */
function toRenderDraw(draw: XraySurfaceDraw): ERenderDraw {
  switch (draw.kind) {
    case EXraySurfaceDraw.OPAQUE:
      return ERenderDraw.OPAQUE;

    case EXraySurfaceDraw.ALPHA_TESTED:
      return ERenderDraw.CUT_OUT;

    case EXraySurfaceDraw.BLENDED:
      return ERenderDraw.BLENDED;

    case EXraySurfaceDraw.ADDED:
      return draw.isWeighted ? ERenderDraw.ALPHA_ADDED : ERenderDraw.ADDED;

    case EXraySurfaceDraw.MULTIPLIED:
      return draw.isDoubled ? ERenderDraw.MULTIPLIED_2X : ERenderDraw.MULTIPLIED;

    case EXraySurfaceDraw.INVISIBLE:
      return ERenderDraw.INVISIBLE;

    case EXraySurfaceDraw.WATER:
      return ERenderDraw.WATER;

    default:
      return assertExhaustive(draw);
  }
}

/**
 * Returns how the renderer draws the surface at a position.
 *
 * @param surfaces - Surfaces the backend resolved, in the order the model or level declares them.
 * @param index - Position of the surface.
 */
export function getRenderSurfaceDraw(
  surfaces: ReadonlyArray<XraySurfaceDescriptor>,
  index: number
): IRenderSurfaceDraw {
  return toRenderSurfaceDraw(surfaces[index] ?? null);
}

/**
 * Returns whether a draw reads the base texture's alpha: to cut it out, to blend it or to weigh what it adds.
 */
export function isAlphaRenderSurfaceDraw(surface: IRenderSurfaceDraw): boolean {
  switch (surface.draw) {
    case ERenderDraw.CUT_OUT:
    case ERenderDraw.BLENDED:
    case ERenderDraw.ALPHA_ADDED:
      return true;

    case ERenderDraw.OPAQUE:
    case ERenderDraw.ADDED:
    case ERenderDraw.MULTIPLIED:
    case ERenderDraw.MULTIPLIED_2X:
    case ERenderDraw.INVISIBLE:
    case ERenderDraw.WATER:
      return false;

    default:
      return assertExhaustive(surface.draw);
  }
}

/**
 * Returns whether the scene's light reaches a surface, false only for a scripted blended pass.
 */
export function isLitSurface(descriptor: Nullable<XraySurfaceDescriptor>): boolean {
  const declaration: Maybe<XraySurfaceDeclaration> = descriptor?.declaration;

  return !(declaration?.kind === EXraySurfaceDeclaration.SCRIPTED && declaration.isBlended);
}

/**
 * Returns whether a surface is a wall mark, which only a scripted pass declares.
 */
export function isWallmarkSurface(descriptor: Nullable<XraySurfaceDescriptor>): boolean {
  const declaration: Maybe<XraySurfaceDeclaration> = descriptor?.declaration;

  return declaration?.kind === EXraySurfaceDeclaration.SCRIPTED && declaration.isWallmark;
}
