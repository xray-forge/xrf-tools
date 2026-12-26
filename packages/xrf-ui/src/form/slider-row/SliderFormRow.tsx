import { IThrottledDraft, useThrottledDraft } from "@xrf/react/throttled-draft";
import { Nullable } from "@xrf/types";
import { ReactElement, useCallback } from "react";

import { BaseComponentProps } from "#/element-types";
import { ISliderReference, ReferenceSlider, SliderReadout, useSliderReference } from "#/form/reference-slider";
import { FormRow } from "#/form/row";

export interface ISliderFormRowProps extends BaseComponentProps {
  label: string;
  description?: string;
  value: number;
  min: number;
  max: number;
  step: number;
  /** Formats the value for the readout and for screen readers; `String` by default. */
  format?: (value: number) => string;
  isDisabled?: boolean;
  /** Path of the setting in the enclosing reference source, which gives the reference value. */
  referencePath?: ReadonlyArray<string>;
  /** Recommended range, inclusive, drawn on the rail; omit it when the setting is not rated. */
  recommended?: readonly [number, number];
  /** Value above which the setting looks the same but costs more, drawn red on the rail; omit it when not measured. */
  wastedAbove?: number;
  /** Called at most once per interval during a drag, and once more on release. */
  onChange: (value: number) => void;
}

/**
 * Labelled, controlled slider with its value, a reset to the reference and the recommended range.
 */
export function SliderFormRow({
  "data-testid": dataTestId = "slider-form-row",
  id,
  className,
  label,
  description,
  value,
  min,
  max,
  step,
  format = String,
  isDisabled = false,
  referencePath,
  recommended,
  wastedAbove,
  onChange,
}: ISliderFormRowProps): ReactElement {
  const draft: IThrottledDraft = useThrottledDraft(value, step, onChange);
  const reference: Nullable<ISliderReference> = useSliderReference(referencePath);
  const referenceValue: Nullable<number> = reference?.value ?? null;

  const onReset = useCallback(() => {
    if (referenceValue !== null) {
      onChange(referenceValue);
    }
  }, [referenceValue, onChange]);

  return (
    <FormRow label={label} description={description} controlId={id}>
      {({ id: controlId, "aria-labelledby": labelId, "aria-describedby": describedBy }) => (
        <div className={"flex items-center gap-4"}>
          <ReferenceSlider
            data-testid={dataTestId}
            id={controlId}
            className={className}
            size={"small"}
            value={draft.value}
            min={min}
            max={max}
            step={step}
            reference={referenceValue}
            recommended={recommended}
            wastedAbove={wastedAbove}
            disabled={isDisabled}
            getAriaValueText={format}
            slotProps={{ input: { "aria-labelledby": labelId, "aria-describedby": describedBy } }}
            onChange={draft.onChange}
            onChangeCommitted={draft.onChangeCommitted}
            onReset={referenceValue === null || isDisabled ? undefined : onReset}
          />
          <SliderReadout
            className={"w-24 shrink-0 justify-end"}
            value={draft.value}
            format={format}
            reference={reference}
            recommended={recommended}
            wastedAbove={wastedAbove}
            isDisabled={isDisabled}
            onReset={onChange}
          />
        </div>
      )}
    </FormRow>
  );
}
