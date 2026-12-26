import { IPanZoomRect, IPanZoomSize } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Sizes a canvas to its pane and returns a cleared context that draws in CSS pixels.
 *
 * @param canvas - Canvas to prepare, or null before it is mounted.
 * @param viewport - Pane size in CSS pixels.
 * @returns The context, or null when the pane is empty or there is no context.
 */
export function prepareCanvas(
  canvas: Nullable<HTMLCanvasElement>,
  viewport: IPanZoomSize
): Nullable<CanvasRenderingContext2D> {
  if (!canvas || viewport.width <= 0 || viewport.height <= 0) {
    return null;
  }

  const ratio: number = window.devicePixelRatio || 1;
  const backingWidth: number = Math.round(viewport.width * ratio);
  const backingHeight: number = Math.round(viewport.height * ratio);

  // Assigning a dimension clears the canvas and its buffer even when the value is unchanged.
  if (canvas.width !== backingWidth || canvas.height !== backingHeight) {
    canvas.width = backingWidth;
    canvas.height = backingHeight;
  }

  const context: Nullable<CanvasRenderingContext2D> = canvas.getContext("2d");

  if (!context) {
    return null;
  }

  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  context.clearRect(0, 0, viewport.width, viewport.height);

  return context;
}

/**
 * Fills a rectangle.
 *
 * @param context - Context to draw into.
 * @param rect - Rectangle in viewport pixels.
 * @param colour - Fill colour.
 */
export function fillRect(context: CanvasRenderingContext2D, rect: IPanZoomRect, colour: string): void {
  context.fillStyle = colour;
  context.fillRect(rect.x, rect.y, rect.width, rect.height);
}

/**
 * Outlines a rectangle, inset by half a pixel so a thin stroke stays within it.
 *
 * @param context - Context to draw into.
 * @param rect - Rectangle in viewport pixels.
 * @param colour - Stroke colour.
 * @param lineWidth - Stroke width in viewport pixels.
 */
export function strokeRect(
  context: CanvasRenderingContext2D,
  rect: IPanZoomRect,
  colour: string,
  lineWidth: number
): void {
  context.strokeStyle = colour;
  context.lineWidth = lineWidth;
  context.strokeRect(toHairline(rect.x), toHairline(rect.y), rect.width - 1, rect.height - 1);
}

/**
 * Moves a one pixel line to a pixel centre, so it is not blurred over two pixels.
 *
 * @param position - Position of the line in CSS pixels.
 * @returns The nearest pixel centre.
 */
export function toHairline(position: number): number {
  return Math.round(position) + 0.5;
}
