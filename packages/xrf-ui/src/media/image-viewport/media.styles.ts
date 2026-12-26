import { IPanZoomPoint } from "@xrf/math";

import { VIEWPORT } from "#/theme";

/**
 * Default origin of a checkerboard: the element's own corner.
 */
const ORIGIN: IPanZoomPoint = { x: 0, y: 0 };

/**
 * Computes a checkerboard background whose squares keep their screen size at any content scale.
 *
 * @param scale - Scale the content is drawn at.
 * @param origin - Position of the element on the content, in content pixels, which aligns its board with the picture's.
 * @returns Background styles for the scaled element.
 */
export function toCheckerboardSizing(
  scale: number,
  origin: IPanZoomPoint = ORIGIN
): { backgroundSize: string; backgroundPosition: string } {
  const square: number = VIEWPORT.checkerboardSquare / scale;
  const { x, y } = origin;

  return {
    backgroundSize: `${square * 2}px ${square * 2}px`,
    backgroundPosition: `${-x}px ${-y}px, ${-x}px ${square - y}px, ${square - x}px ${-square - y}px, ${-square - x}px ${-y}px`,
  };
}
