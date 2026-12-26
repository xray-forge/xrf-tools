import { saturate } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { sliderClasses } from "#/form/control";
import { SLIDER_REFERENCE } from "#/theme";
import { SystemStyleObject, Theme } from "#/theme/styles";

/**
 * Returns the styles of a slider's reference notch and its rated rail.
 *
 * The recommended range is a band on a rail taller than the track. The rail is neutral outside the band and red past
 * the useful end, and fades while the slider is disabled.
 *
 * @param recommended - Recommended range, or null when the setting is not rated.
 * @param min - Lowest value of the slider.
 * @param max - Highest value of the slider.
 * @param wastedAbove - Value past which a higher one only costs more, or null when not measured.
 * @returns Style callback for the slider's `sx`.
 */
export function getSliderReferenceSx(
  recommended: Nullable<readonly [number, number]> | undefined,
  min: number,
  max: number,
  wastedAbove?: Nullable<number>
): (theme: Theme) => SystemStyleObject<Theme> {
  return (theme: Theme): SystemStyleObject<Theme> => {
    const palette = (theme.vars ?? theme).palette;
    const notch: SystemStyleObject<Theme> = {
      [`& .${sliderClasses.mark}`]: {
        backgroundColor: palette.text.secondary,
        height: SLIDER_REFERENCE.notchHeight,
        width: SLIDER_REFERENCE.notchWidth,
        borderRadius: `${SLIDER_REFERENCE.notchWidth / 2}px`,
        opacity: 1,
      },
      [`& .${sliderClasses.markActive}`]: { backgroundColor: palette.text.secondary, opacity: 1 },
      [`&.${sliderClasses.disabled} .${sliderClasses.mark}`]: { opacity: theme.palette.action.disabledOpacity },
    };

    const isWasted: boolean = wastedAbove !== null && wastedAbove !== undefined && wastedAbove < max;

    if ((!recommended && !isWasted) || max <= min) {
      return notch;
    }

    const outside: string = `color-mix(in srgb, ${palette.text.primary} ${SLIDER_REFERENCE.railShare * 100}%, transparent)`;
    const inside: string = `color-mix(in srgb, ${palette.success.main} ${SLIDER_REFERENCE.bandShare * 100}%, transparent)`;
    const wasted: string = `color-mix(in srgb, ${palette.error.main} ${SLIDER_REFERENCE.wastedShare * 100}%, transparent)`;
    const low: string = toTrackShare(recommended?.[0] ?? min, min, max);
    // The band ends at the start of the wasted range when the two overlap.
    const high: string = toTrackShare(Math.min(recommended?.[1] ?? min, wastedAbove ?? max), min, max);
    const end: string = isWasted ? toTrackShare(wastedAbove as number, min, max) : "100%";
    const band: string = recommended ? `${inside} ${low} ${high}, ` : "";

    return {
      ...notch,
      [`& .${sliderClasses.rail}`]: {
        opacity: 1,
        height: SLIDER_REFERENCE.railHeight,
        borderRadius: `${SLIDER_REFERENCE.railHeight / 2}px`,
        background:
          `linear-gradient(to right, ${outside} 0 ${low}, ${band}${outside} ${high} ${end}` +
          (isWasted ? `, ${wasted} ${end} 100%)` : ")"),
      },
      [`&.${sliderClasses.disabled} .${sliderClasses.rail}`]: { opacity: theme.palette.action.disabledOpacity },
    };
  };
}

/**
 * Returns the position of a value between `min` and `max` as a CSS percentage, clamped to the track.
 */
function toTrackShare(at: number, min: number, max: number): string {
  return `${(saturate((at - min) / (max - min)) * 100).toFixed(2)}%`;
}
