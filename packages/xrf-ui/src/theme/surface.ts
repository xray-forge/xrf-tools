import { parseHexColor, toRawColor } from "@xrf/math";

import { ACCENT, ColorScheme, GRADIENT, HEADER_HIGHLIGHT, INSET_TONE, STATE, toSharePercent } from "./tokens";

/**
 * Colour stop of a gradient: sRGB channels and alpha, each from 0 to 1.
 */
export type TGradientStop = [number, number, number, number];

/**
 * Gradient as numbers, for a painter other than CSS: an angle in degrees and two stops.
 */
export interface IGradientStops {
  angle: number;
  first: TGradientStop;
  last: TGradientStop;
}

/**
 * Returns the gradient of `getGradientImage` as an angle and stops.
 */
export function getGradientStops(scheme: ColorScheme): IGradientStops {
  return {
    angle: GRADIENT.angle,
    first: toGradientStop(ACCENT.secondary.main[scheme], GRADIENT.secondary[scheme]),
    last: toGradientStop(ACCENT.primary.main[scheme], GRADIENT.primary[scheme]),
  };
}

/**
 * Creates a colour stop from a hex colour and its alpha.
 */
function toGradientStop(hex: string, share: number): TGradientStop {
  return [...toRawColor(parseHexColor(hex)), share];
}

/**
 * Returns the diagonal accent gradient of the frame and the reading plane as a CSS image.
 */
export function getGradientImage(scheme: ColorScheme): string {
  return (
    `linear-gradient(${GRADIENT.angle}deg, ` +
    `color-mix(in srgb, ${ACCENT.secondary.main[scheme]} ` +
    `${toSharePercent(GRADIENT.secondary[scheme])}, transparent), ` +
    `color-mix(in srgb, ${ACCENT.primary.main[scheme]} ${toSharePercent(GRADIENT.primary[scheme])}, transparent))`
  );
}

/**
 * Fill of an inset on any level, published per scheme by `variables.ts`.
 */
export const INSET_FILL: string = "var(--xrf-inset)";

/**
 * Returns the translucent fill of an inset that holds input or a nested listing.
 */
export function getInsetFill(scheme: ColorScheme): string {
  return `color-mix(in srgb, ${INSET_TONE} ${toSharePercent(STATE.inset[scheme])}, transparent)`;
}

/**
 * Returns the highlight of a header band as a CSS image: a file header or a panel's title row.
 */
export function getHeaderHighlightImage(scheme: ColorScheme): string {
  return (
    `linear-gradient(180deg, ` +
    `rgba(255, 255, 255, ${HEADER_HIGHLIGHT.highlight[scheme]}) 0%, ` +
    `rgba(255, 255, 255, 0) ${HEADER_HIGHLIGHT.fadeAt}, ` +
    `rgba(0, 0, 0, ${HEADER_HIGHLIGHT.shade[scheme]}) 100%)`
  );
}
