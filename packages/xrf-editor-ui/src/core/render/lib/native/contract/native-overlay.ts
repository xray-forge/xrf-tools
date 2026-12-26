import { ERenderOverlay, RenderOverlay, RenderOverlaySegment } from "@xrf/ipc/types/xrf-renderer-contract";

/**
 * Width of the editor's overlay lines and skeletons, in CSS pixels.
 */
export const NATIVE_LINE_WIDTH: number = 1;

/**
 * Converts line segments to a native overlay, `NATIVE_LINE_WIDTH` wide.
 *
 * @param segments - Line segments with a colour at each end.
 * @param isDepthTested - Whether the scene in front hides them.
 */
export function toNativeLines(segments: Array<RenderOverlaySegment>, isDepthTested: boolean): RenderOverlay {
  return { isDepthTested, kind: ERenderOverlay.LINES, segments, width: NATIVE_LINE_WIDTH };
}
