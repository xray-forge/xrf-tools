import { ERenderDraw } from "@/core/render/lib/surface/render-draw";

/**
 * Pass of the frame that draws a surface.
 */
export enum ERenderPass {
  /** Into the G-buffer, lit by the deferred passes. */
  DEFERRED = "deferred",
  /** Into the G-buffer's albedo, before any light: the engine's wall mark phase. */
  WALLMARK = "wallmark",
  /** Composited over the tonemapped frame. */
  FORWARD = "forward",
  /** Composited over the lit frame before the forward surfaces, with its distortion written beside it. */
  WATER = "water",
}

/**
 * Returns the pass that draws a surface.
 *
 * @param draw - Way the surface is drawn.
 * @param isWallmark - Whether a composited surface is a wall mark, which goes into the albedo before light.
 */
export function toRenderPass(draw: ERenderDraw, isWallmark: boolean = false): ERenderPass {
  if (draw === ERenderDraw.OPAQUE || draw === ERenderDraw.CUT_OUT) {
    return ERenderPass.DEFERRED;
  }

  if (draw === ERenderDraw.WATER) {
    return ERenderPass.WATER;
  }

  return isWallmark ? ERenderPass.WALLMARK : ERenderPass.FORWARD;
}
