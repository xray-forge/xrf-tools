import { call, TFlow } from "@xrf/flow";
import { RenderLevelHit } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";

/**
 * Hover picks of a viewport, limited to one request at a time.
 *
 * A point that arrives during a request waits for it. The owner cancels the waiting flow when a newer point arrives, so
 * renderer readbacks never queue up.
 */
export class LevelHoverPick {
  /** Current request, resolved even when the pick fails, or null. */
  private hovering: Nullable<Promise<void>> = null;

  /**
   * Picks what is drawn under a point after the current request settles; glass stops the pick.
   *
   * @param point - Point in CSS pixels from the viewport's top left corner.
   * @param getViewport - Returns the viewport once the current request settles, or null when it or its content is gone.
   * @returns The hit, or null for no hit or no viewport.
   */
  public *pick(point: IRenderViewPoint, getViewport: () => Nullable<NativeViewport>): TFlow<Nullable<RenderLevelHit>> {
    if (this.hovering) {
      yield* call(this.hovering);
    }

    // The viewport or its content may be gone after the wait.
    const viewport: Nullable<NativeViewport> = getViewport();

    if (!viewport) {
      return null;
    }

    const picking: Promise<Nullable<RenderLevelHit>> = viewport.pick({ x: point.x, y: point.y, isThrough: false });

    const settled: Promise<void> = picking
      .then(
        () => undefined,
        () => undefined
      )
      .then(() => {
        if (this.hovering === settled) {
          this.hovering = null;
        }
      });

    this.hovering = settled;

    return yield* call(picking);
  }

  /**
   * Forgets the current request, whose content is no longer shown.
   */
  public reset(): void {
    this.hovering = null;
  }
}
