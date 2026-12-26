/**
 * Box on the page in CSS pixels, with edges as `getBoundingClientRect` gives them.
 */
export interface ICssBox {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/**
 * Length for each side of a box, in CSS pixels.
 */
export interface ICssEdges {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

/**
 * Radius for each corner of a box, in CSS pixels.
 */
export interface ICssCorners {
  topLeft: number;
  topRight: number;
  bottomRight: number;
  bottomLeft: number;
}

/**
 * Largest distance between edges that count as equal, in CSS pixels, since layout gives fractions of a pixel.
 */
const EDGE_TOLERANCE: number = 0.5;

/**
 * Computed `overflow` values that clip content.
 */
const CLIPPING_OVERFLOWS: ReadonlySet<string> = new Set(["auto", "clip", "hidden", "scroll"]);

/**
 * Reads the border widths from a computed style.
 */
export function readBorderWidths(style: CSSStyleDeclaration): ICssEdges {
  return {
    bottom: readLength(style.borderBottomWidth),
    left: readLength(style.borderLeftWidth),
    right: readLength(style.borderRightWidth),
    top: readLength(style.borderTopWidth),
  };
}

/**
 * Reads the corner radii from a computed style; a percentage or an elliptical radius gives its first number.
 */
export function readBorderRadii(style: CSSStyleDeclaration): ICssCorners {
  return {
    bottomLeft: readLength(style.borderBottomLeftRadius),
    bottomRight: readLength(style.borderBottomRightRadius),
    topLeft: readLength(style.borderTopLeftRadius),
    topRight: readLength(style.borderTopRightRadius),
  };
}

/**
 * Returns whether an element clips its content to its padding box on either axis.
 */
export function isClipping(style: CSSStyleDeclaration): boolean {
  return CLIPPING_OVERFLOWS.has(style.overflowX) || CLIPPING_OVERFLOWS.has(style.overflowY);
}

/**
 * Returns the padding box of an element, to which it clips its content.
 *
 * @param border - Border box of the element.
 * @param borders - Border widths of the element.
 */
export function toPaddingBox(border: ICssBox, borders: ICssEdges): ICssBox {
  return {
    bottom: border.bottom - borders.bottom,
    left: border.left + borders.left,
    right: border.right - borders.right,
    top: border.top + borders.top,
  };
}

/**
 * Returns the corner radii of the padding box: each border radius less the wider border at that corner.
 */
export function toPaddingRadii(radii: ICssCorners, borders: ICssEdges): ICssCorners {
  return {
    bottomLeft: Math.max(0, radii.bottomLeft - Math.max(borders.bottom, borders.left)),
    bottomRight: Math.max(0, radii.bottomRight - Math.max(borders.bottom, borders.right)),
    topLeft: Math.max(0, radii.topLeft - Math.max(borders.top, borders.left)),
    topRight: Math.max(0, radii.topRight - Math.max(borders.top, borders.right)),
  };
}

/**
 * Returns the overlap of two boxes.
 */
export function intersectBoxes(first: ICssBox, second: ICssBox): ICssBox {
  return {
    bottom: Math.min(first.bottom, second.bottom),
    left: Math.max(first.left, second.left),
    right: Math.min(first.right, second.right),
    top: Math.max(first.top, second.top),
  };
}

/**
 * Returns whether the first box covers the second, within the edge tolerance.
 */
export function isCovering(first: ICssBox, second: ICssBox): boolean {
  return (
    first.left <= second.left + EDGE_TOLERANCE &&
    first.top <= second.top + EDGE_TOLERANCE &&
    first.right >= second.right - EDGE_TOLERANCE &&
    first.bottom >= second.bottom - EDGE_TOLERANCE
  );
}

/**
 * Returns the outer box's radii at the corners the inner box touches, and 0 at the others.
 */
export function getSharedCorners(inner: ICssBox, outer: ICssBox, radii: ICssCorners): ICssCorners {
  const isLeft: boolean = isSameEdge(inner.left, outer.left);
  const isTop: boolean = isSameEdge(inner.top, outer.top);
  const isRight: boolean = isSameEdge(inner.right, outer.right);
  const isBottom: boolean = isSameEdge(inner.bottom, outer.bottom);

  return {
    bottomLeft: isBottom && isLeft ? radii.bottomLeft : 0,
    bottomRight: isBottom && isRight ? radii.bottomRight : 0,
    topLeft: isTop && isLeft ? radii.topLeft : 0,
    topRight: isTop && isRight ? radii.topRight : 0,
  };
}

/**
 * Returns the larger radius at each corner.
 */
export function maxCorners(first: ICssCorners, second: ICssCorners): ICssCorners {
  return {
    bottomLeft: Math.max(first.bottomLeft, second.bottomLeft),
    bottomRight: Math.max(first.bottomRight, second.bottomRight),
    topLeft: Math.max(first.topLeft, second.topLeft),
    topRight: Math.max(first.topRight, second.topRight),
  };
}

function isSameEdge(first: number, second: number): boolean {
  return Math.abs(first - second) <= EDGE_TOLERANCE;
}

function readLength(length: string): number {
  return Number.parseFloat(length) || 0;
}
