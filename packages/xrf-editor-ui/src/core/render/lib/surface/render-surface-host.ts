/**
 * Host that draws into an element a view gives it.
 */
export interface IRenderSurfaceHost {
  /**
   * Starts drawing into an element.
   *
   * @param container - Element the drawing fills.
   */
  attach(container: HTMLElement): void;
  /**
   * Stops drawing and releases the element.
   */
  detach(): void;
}
