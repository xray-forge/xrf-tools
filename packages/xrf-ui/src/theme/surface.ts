import { parseHexColor, toRawColor } from "@xrf/math";

import { ACCENT, ColorScheme, GRADIENT, HEADER_HIGHLIGHT, INSET_TONE, STATE, toSharePercent } from "./tokens";

/** A gradient's colour stop: sRGB channels and alpha, each from 0 to 1. */
export type TGradientStop = [number, number, number, number];

/** The gradient as numbers, for a painter that is not CSS: its angle in degrees and its two stops. */
export interface IGradientStops {
  angle: number;
  first: TGradientStop;
  last: TGradientStop;
}

/**
 * @param scheme - The colour scheme shown.
 * @returns The same gradient `getGradientImage` paints, as its angle and stops.
 */
export function getGradientStops(scheme: ColorScheme): IGradientStops {
  return {
    angle: GRADIENT.angle,
    first: toGradientStop(ACCENT.secondary.main[scheme], GRADIENT.secondary[scheme]),
    last: toGradientStop(ACCENT.primary.main[scheme], GRADIENT.primary[scheme]),
  };
}

function toGradientStop(hex: string, share: number): TGradientStop {
  return [...toRawColor(parseHexColor(hex)), share];
}

/** Diagonal accent gradient over the frame and the reading plane. */
export function getGradientImage(scheme: ColorScheme): string {
  return (
    `linear-gradient(${GRADIENT.angle}deg, ` +
    `color-mix(in srgb, ${ACCENT.secondary.main[scheme]} ` +
    `${toSharePercent(GRADIENT.secondary[scheme])}, transparent), ` +
    `color-mix(in srgb, ${ACCENT.primary.main[scheme]} ${toSharePercent(GRADIENT.primary[scheme])}, transparent))`
  );
}

/** An inset's own fill, published per scheme by `variables.ts`. It is an inset on a level, not a level of its own. */
export const INSET_FILL: string = "var(--xrf-inset)";

/**
 * An inset holding input or a nested listing, as a translucent scrim so it composites over whichever level hosts it.
 */
export function getInsetFill(scheme: ColorScheme): string {
  return `color-mix(in srgb, ${INSET_TONE} ${toSharePercent(STATE.inset[scheme])}, transparent)`;
}

/**
 * The highlight over the band a surface names itself in: the file header over the body, and a panel's title row.
 */
export function getHeaderHighlightImage(scheme: ColorScheme): string {
  return (
    `linear-gradient(180deg, ` +
    `rgba(255, 255, 255, ${HEADER_HIGHLIGHT.highlight[scheme]}) 0%, ` +
    `rgba(255, 255, 255, 0) ${HEADER_HIGHLIGHT.fadeAt}, ` +
    `rgba(0, 0, 0, ${HEADER_HIGHLIGHT.shade[scheme]}) 100%)`
  );
}
