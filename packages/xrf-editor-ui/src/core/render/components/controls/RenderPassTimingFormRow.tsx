import { BaseComponentProps } from "@xrf/ui/element-types";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ReactElement } from "react";

/**
 * Label of the switch that times every pass on the GPU.
 */
export const RENDER_PASS_TIMING_LABEL: string = "GPU time per pass";

/**
 * Description of the switch that times every pass on the GPU, with its cost.
 */
export const RENDER_PASS_TIMING_DESCRIPTION: string =
  "Shows each pass's GPU time in the readout. Costs 1-5% of the frame rate.";

export interface IRenderPassTimingFormRowProps extends BaseComponentProps {
  /** Whether every pass is timed on the GPU. */
  isChecked: boolean;
  onChange: (isGpuTimed: boolean) => void;
}

/**
 * Settings row that turns GPU timing of every pass on or off.
 */
export function RenderPassTimingFormRow({
  "data-testid": dataTestId = "render-pass-timing-form-row",
  id,
  className,
  isChecked,
  onChange,
}: IRenderPassTimingFormRowProps): ReactElement {
  return (
    <CheckboxFormRow
      data-testid={dataTestId}
      id={id}
      className={className}
      label={RENDER_PASS_TIMING_LABEL}
      description={RENDER_PASS_TIMING_DESCRIPTION}
      isChecked={isChecked}
      onChange={onChange}
    />
  );
}
