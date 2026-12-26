/**
 * Reason shown on lit-body controls while the flat picture is on screen.
 */
export const SURFACE_ONLY: string = "Lit surface only";

/**
 * Explains why shading with the bump pair is unavailable.
 *
 * @param isSurface - Whether the lit body is on screen.
 * @param hasBump - Whether the open texture declares a pair.
 * @param isLit - Whether a light shades the body.
 * @returns The first reason that applies, or undefined when the toggle is available.
 */
export function describeUnavailableBump(isSurface: boolean, hasBump: boolean, isLit: boolean): string | undefined {
  if (!isSurface) {
    return SURFACE_ONLY;
  }

  if (!hasBump) {
    return "This texture declares no bump pair";
  }

  return isLit ? undefined : "Nothing to shade with the light off";
}
