import { Nullable } from "@xrf/types";
import { ReactElement, useCallback } from "react";

import { BaseComponentProps } from "#/element-types";
import { ValueReset } from "#/form/value-reset";
import { Tooltip } from "#/overlay";
import { cn } from "#/theme";
import { Typography } from "#/typography";

import { describeSliderRecommendation, ISliderReference, isSliderWasted } from "./slider-reference";

export interface ISliderReadoutProps extends BaseComponentProps {
  value: number;
  format: (value: number) => string;
  reference: Nullable<ISliderReference>;
  recommended?: Nullable<readonly [number, number]>;
  wastedAbove?: Nullable<number>;
  /** Whether to use the popovers' small monospace text instead of the settings' body text. */
  isCompact?: boolean;
  isDisabled?: boolean;
  onReset: (value: number) => void;
}

/**
 * Value of a slider, with a reset to the reference while the two read differently.
 *
 * It takes the warning colour outside the recommended range and the error colour past the useful end, with the reason
 * in a tooltip.
 */
export function SliderReadout({
  "data-testid": dataTestId = "slider-readout",
  id,
  className,
  value,
  format,
  reference,
  recommended,
  wastedAbove,
  isCompact = false,
  isDisabled = false,
  onReset,
}: ISliderReadoutProps): ReactElement {
  const warning: Nullable<string> = describeSliderRecommendation(value, recommended, wastedAbove);
  const isWasted: boolean = isSliderWasted(value, wastedAbove);
  const referenceValue: Nullable<number> = reference?.value ?? null;
  const resetLabel: Nullable<string> =
    reference && referenceValue !== null && format(referenceValue) !== format(value)
      ? `Reset to ${reference.label}: ${format(referenceValue)}`
      : null;

  const onResetClick = useCallback(() => {
    if (referenceValue !== null) {
      onReset(referenceValue);
    }
  }, [referenceValue, onReset]);

  return (
    <span data-testid={dataTestId} id={id} className={cn("inline-flex items-center gap-0.5", className)}>
      {resetLabel ? <ValueReset label={resetLabel} isDisabled={isDisabled} onReset={onResetClick} /> : null}

      <Tooltip title={warning ?? ""} disableHoverListener={!warning}>
        <Typography
          component={"span"}
          variant={isCompact ? "caption" : "body2"}
          className={cn("tabular-nums", isCompact && "font-mono")}
          sx={{
            color: isDisabled ? "text.disabled" : isWasted ? "error.main" : warning ? "warning.main" : "text.primary",
          }}
        >
          {format(value)}
        </Typography>
      </Tooltip>
    </span>
  );
}
