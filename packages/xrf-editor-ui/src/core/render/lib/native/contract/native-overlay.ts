import { ERenderOverlay, RenderOverlay, RenderOverlaySegment } from "@xrf/ipc/types/xrf-renderer-contract";

/** CSS pixels the editor's overlay lines and skeletons are drawn wide. */
export const NATIVE_LINE_WIDTH: number = 1;

/**
 * @param segments - Line segments with a colour at every end.
 * @param isDepthTested - Whether what the scene draws in front hides them.
 * @returns The same, as a native viewport draws them, `NATIVE_LINE_WIDTH` wide.
 */
export function toNativeLines(segments: Array<RenderOverlaySegment>, isDepthTested: boolean): RenderOverlay {
  return { isDepthTested, kind: ERenderOverlay.LINES, segments, width: NATIVE_LINE_WIDTH };
}
