import { Maybe, Nullable, Optional } from "@xrf/types";
import { createContext, useContext } from "react";

/**
 * Reference value of one slider and its source.
 */
export interface ISliderReference {
  /** Value a reset returns to, or null when the source has none for this setting. */
  value: Nullable<number>;
  /** Name of the source, such as "Settings" or "Base preset". */
  label: string;
}

/**
 * Source of reference values for the sliders inside it, looked up by a setting's path.
 */
export interface ISliderReferenceSource {
  label: string;
  resolve: (path: ReadonlyArray<string>) => Nullable<number>;
}

/**
 * Source used by the sliders inside a provider; null outside one, where sliders show no reference.
 */
export const SliderReferenceContext = createContext<Nullable<ISliderReferenceSource>>(null);

/**
 * Warnings for a value below and above the recommended range.
 */
export const SLIDER_BELOW_RECOMMENDED: string = "Below the recommended range: visible misses or artefacts";
export const SLIDER_ABOVE_RECOMMENDED: string = "Past the recommended range: costs more for little visible gain";

/**
 * Warning for a value past the measured useful end.
 */
export const SLIDER_WASTED: string = "Wasted: measured to look the same as lower values while costing more";

/**
 * Finds a slider's reference in the nearest source.
 *
 * @param path - Path of the setting in the source; undefined for a slider without one.
 * @returns The reference, or null without a source or a path.
 */
export function useSliderReference(path: Optional<ReadonlyArray<string>>): Nullable<ISliderReference> {
  const source: Nullable<ISliderReferenceSource> = useContext(SliderReferenceContext);

  return source && path ? { label: source.label, value: source.resolve(path) } : null;
}

/**
 * Describes why a slider's value is not recommended.
 *
 * @param value - Slider's value.
 * @param recommended - Recommended range, inclusive, if the setting is rated.
 * @param wastedAbove - Value above which the setting only costs more, if measured.
 * @returns The warning, or null when there is none. A wasted value is reported first.
 */
export function describeSliderRecommendation(
  value: number,
  recommended: Maybe<readonly [number, number]>,
  wastedAbove?: Maybe<number>
): Nullable<string> {
  if (isSliderWasted(value, wastedAbove)) {
    return SLIDER_WASTED;
  }

  if (!recommended) {
    return null;
  }

  if (value < recommended[0]) {
    return SLIDER_BELOW_RECOMMENDED;
  }

  return value > recommended[1] ? SLIDER_ABOVE_RECOMMENDED : null;
}

/**
 * Returns whether a value is past the measured useful end.
 *
 * @param value - Slider's value.
 * @param wastedAbove - Value above which the setting only costs more; without one no value is wasted.
 */
export function isSliderWasted(value: number, wastedAbove: Maybe<number>): boolean {
  return wastedAbove !== null && wastedAbove !== undefined && value > wastedAbove;
}
