import { Nullable } from "@xrf/types";
import { SyntheticEvent, useCallback } from "react";

import { DEFAULT_DRAFT_INTERVAL, IThrottledValue, useThrottledValue } from "#/throttled-value";

/**
 * Value a slider reports, for one thumb or several.
 */
export type TSliderValue = number | ReadonlyArray<number>;

/**
 * Events that commit one discrete step rather than a release: a key, or a change of the slider's hidden input.
 */
const STEP_COMMIT_EVENTS: ReadonlySet<string> = new Set(["keydown", "change"]);

/**
 * Value and handlers for a MUI `Slider`.
 */
export interface IThrottledDraft {
  /** Value to show: the dragged one, or the owner's. */
  value: number;
  /** Records a dragged value, reported to the owner at most once per interval. */
  onChange: (event: Event, value: TSliderValue) => void;
  /** Ends the gesture and reports its last value. The value passed is ignored, since MUI's can be stale. */
  onChangeCommitted: (event: Event | SyntheticEvent, value: TSliderValue) => void;
}

/**
 * Applies {@link useThrottledValue} to a MUI `Slider` with one thumb.
 *
 * @param value - Value the owner holds.
 * @param step - Step of the slider. Values less than half a step apart count as equal, since the owner may return a
 *   rounded value; without a positive step they compare exactly.
 * @param onChange - Called with the new value.
 * @param intervalMs - Least time between two calls, in milliseconds.
 */
export function useThrottledDraft(
  value: number,
  step: number,
  onChange: (value: number) => void,
  intervalMs: number = DEFAULT_DRAFT_INTERVAL
): IThrottledDraft {
  // Only a positive, finite step gives a tolerance; any other compares exactly.
  const tolerance: number = step > 0 && Number.isFinite(step) ? step / 2 : 0;
  const isSame = useCallback(
    (left: number, right: Nullable<number>): boolean =>
      right !== null && (tolerance > 0 ? Math.abs(left - right) < tolerance : Object.is(left, right)),
    [tolerance]
  );
  const draft: IThrottledValue<number> = useThrottledValue(value, isSame, onChange, intervalMs);
  const { change, end } = draft;

  const onSliderChange = useCallback(
    (_: Event, next: TSliderValue): void => change(typeof next === "number" ? next : next[0]),
    [change]
  );
  const onSliderCommitted = useCallback(
    (event: Event | SyntheticEvent): void => end(STEP_COMMIT_EVENTS.has(event.type)),
    [end]
  );

  return { onChange: onSliderChange, onChangeCommitted: onSliderCommitted, value: draft.value };
}
