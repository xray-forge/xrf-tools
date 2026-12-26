import { Nullable } from "@xrf/types";
import { ReactElement, useMemo } from "react";

import { Slider, SliderProps } from "#/form/control";
import { getSliderReferenceSx } from "#/theme/sx";

import { isSliderWasted } from "./slider-reference";

export interface IReferenceSliderProps extends Omit<SliderProps, "marks" | "color" | "value"> {
  value: number;
  min: number;
  max: number;
  /** Value a reset returns to, marked on the track; omit it when there is none. */
  reference?: Nullable<number>;
  /** Recommended range, inclusive, drawn on the rail; omit it when the setting is not rated. */
  recommended?: Nullable<readonly [number, number]>;
  /** Value above which the setting only costs more, drawn red on the rail; omit it when not measured. */
  wastedAbove?: Nullable<number>;
  /** Called on a double click. */
  onReset?: () => void;
}

/**
 * MUI slider that marks a reference value, a recommended range and a wasted end.
 *
 * It takes the warning colour outside the range and the error colour past the useful end.
 */
export function ReferenceSlider({
  value,
  min,
  max,
  reference,
  recommended,
  wastedAbove,
  onReset,
  sx,
  ...props
}: IReferenceSliderProps): ReactElement {
  const isOutside: boolean = !!recommended && (value < recommended[0] || value > recommended[1]);
  const isWasted: boolean = isSliderWasted(value, wastedAbove);
  const marks: Array<{ value: number }> = useMemo(
    () =>
      reference !== null && reference !== undefined && reference >= min && reference <= max
        ? [{ value: reference }]
        : [],
    [reference, min, max]
  );

  return (
    <Slider
      {...props}
      value={value}
      min={min}
      max={max}
      marks={marks}
      color={isWasted ? "error" : isOutside ? "warning" : "primary"}
      sx={[getSliderReferenceSx(recommended, min, max, wastedAbove), ...(Array.isArray(sx) ? sx : [sx])]}
      onDoubleClick={onReset}
    />
  );
}
