import { IThrottledDraft, useThrottledDraft } from "@xrf/react/throttled-draft";
import { Nullable } from "@xrf/types";
import { ReactElement, useCallback } from "react";

import { BaseComponentProps } from "#/element-types";
import { ISliderReference, ReferenceSlider, SliderReadout, useSliderReference } from "#/form/reference-slider";

import { EditorPopoverRow, IEditorPopoverRowControlProps } from "./EditorPopoverRow";

export interface IEditorPopoverSliderRowProps extends BaseComponentProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  /** Formats the value for the readout and a screen reader; the only place for its unit. */
  format: (value: number) => string;
  /** Effect of the setting, shown in the label's tooltip. */
  description?: string;
  /** Source of the value, such as its config key, shown in the tooltip after the description. */
  hint?: string;
  /** Whether the slider shows its value but cannot be moved. */
  isDisabled?: boolean;
  /** Path of the setting in the nearest `SliderReferenceContext` source, whose value is marked on the rail. */
  referencePath?: ReadonlyArray<string>;
  /** Recommended range, drawn on the rail; omit it when the setting is not rated. */
  recommended?: readonly [number, number];
  /** Value past which a higher one only costs more, drawn red on the rail; omit it when not measured. */
  wastedAbove?: number;
  /** Called at a limited rate during a drag, and at once when it ends. */
  onChange: (value: number) => void;
}

/**
 * Row of a toolbar popover with a numeric slider and its readout.
 */
export function EditorPopoverSliderRow({
  "data-testid": dataTestId = "editor-popover-slider-row",
  id,
  className,
  label,
  value,
  min,
  max,
  step,
  format,
  description,
  hint,
  isDisabled = false,
  referencePath,
  recommended,
  wastedAbove,
  onChange,
}: IEditorPopoverSliderRowProps): ReactElement {
  const draft: IThrottledDraft = useThrottledDraft(value, step, onChange);
  const reference: Nullable<ISliderReference> = useSliderReference(referencePath);
  const referenceValue: Nullable<number> = reference?.value ?? null;

  const onReset = useCallback(() => {
    if (referenceValue !== null) {
      onChange(referenceValue);
    }
  }, [referenceValue, onChange]);

  return (
    <EditorPopoverRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={[description, hint].filter(Boolean).join(" ") || undefined}
      isDisabled={isDisabled}
    >
      {(control: IEditorPopoverRowControlProps) => (
        <>
          <ReferenceSlider
            className={"min-w-0 flex-1"}
            size={"small"}
            min={min}
            max={max}
            step={step}
            value={draft.value}
            reference={referenceValue}
            recommended={recommended}
            wastedAbove={wastedAbove}
            disabled={isDisabled}
            getAriaValueText={format}
            slotProps={{ input: control }}
            onChange={draft.onChange}
            onChangeCommitted={draft.onChangeCommitted}
            onReset={referenceValue === null || isDisabled ? undefined : onReset}
          />

          <SliderReadout
            className={"ml-2 w-popover-readout shrink-0 justify-end"}
            value={draft.value}
            format={format}
            reference={reference}
            recommended={recommended}
            wastedAbove={wastedAbove}
            isCompact={true}
            isDisabled={isDisabled}
            onReset={onChange}
          />
        </>
      )}
    </EditorPopoverRow>
  );
}
