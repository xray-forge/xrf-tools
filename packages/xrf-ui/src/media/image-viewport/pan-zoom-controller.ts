import { IPanZoomState, PAN_ZOOM_FIT } from "@xrf/math";

/**
 * Callback for a camera move, without arguments.
 */
export type TPanZoomListener = () => void;

/**
 * Camera that one or more viewports look through, held outside React.
 *
 * Two viewports sharing a controller always show the same part of their pictures.
 */
export class PanZoomController {
  private state: IPanZoomState = PAN_ZOOM_FIT;

  private readonly listeners: Set<TPanZoomListener> = new Set();

  /**
   * Returns the current camera.
   */
  public get(): IPanZoomState {
    return this.state;
  }

  /**
   * Moves the camera and notifies every listener; setting the same state does nothing.
   *
   * @param next - New camera, or a function deriving it from the current one.
   */
  public set(next: IPanZoomState | ((current: IPanZoomState) => IPanZoomState)): void {
    const resolved: IPanZoomState = typeof next === "function" ? next(this.state) : next;

    if (resolved === this.state) {
      return;
    }

    this.state = resolved;

    for (const listener of this.listeners) {
      listener();
    }
  }

  /**
   * Subscribes to camera moves.
   *
   * @param listener - Called after every move; read the camera with `get`.
   * @returns Function that unsubscribes.
   */
  public subscribe(listener: TPanZoomListener): () => void {
    this.listeners.add(listener);

    return () => {
      this.listeners.delete(listener);
    };
  }
}
