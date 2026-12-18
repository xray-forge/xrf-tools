import { IPanZoomPoint } from "@xrf/math";

import { VIEWPORT } from "#/theme";

/** Where a board starts on the element it is drawn on: its own corner. */
const ORIGIN: IPanZoomPoint = { x: 0, y: 0 };

/**
 * The checkerboard, sized so its squares stay the same size on screen whatever the content is scaled to.
 *
 * @param scale - Content scale the board is being drawn at.
 * @param origin - Where the element lies on the content, in content pixels, so its board lines up with the picture's.
 * @returns Background sizing to write onto the scaled element.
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
