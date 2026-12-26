import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement, useCallback } from "react";
import { fn } from "storybook/test";

import { useArgChange, withReadingColumn } from "#/testing/stories";

import { IReferenceSliderProps, ReferenceSlider } from "./ReferenceSlider";
import { SliderReadout } from "./SliderReadout";

const REFERENCE_LABEL: string = "Base preset";

function formatMetres(value: number): string {
  return `${value} m`;
}

function toDraggedArgs(_event: Event, value: number | Array<number>): Partial<IReferenceSliderProps> {
  return { value: Array.isArray(value) ? value[0] : value };
}

/**
 * Returns the args after a double click, which resets the slider to its reference.
 */
function toReferenceArgs({ reference, value }: IReferenceSliderProps): Partial<IReferenceSliderProps> {
  return { value: reference ?? value };
}

/**
 * Slider with its readout beside it, as `SliderFormRow` and the popover rows lay them out.
 */
function ReferenceSliderStory(args: IReferenceSliderProps): ReactElement {
  const onChange = useArgChange(args.onChange, toDraggedArgs);
  const onReset = useArgChange(args.onReset, toReferenceArgs);

  /**
   * The readout passes the reference to its reset, but the args already hold it.
   */
  const onReadoutReset = useCallback(() => onReset(), [onReset]);

  return (
    <div className={"flex items-center gap-4"}>
      <ReferenceSlider {...args} onChange={onChange} onReset={args.onReset ? onReset : undefined} />
      <SliderReadout
        className={"w-24 shrink-0 justify-end"}
        value={args.value}
        format={formatMetres}
        reference={typeof args.reference === "number" ? { label: REFERENCE_LABEL, value: args.reference } : null}
        recommended={args.recommended}
        wastedAbove={args.wastedAbove}
        isDisabled={args.disabled}
        onReset={onReadoutReset}
      />
    </div>
  );
}

const meta = {
  title: "Components/Form/ReferenceSlider",
  component: ReferenceSlider,
  render: ReferenceSliderStory,
  decorators: [withReadingColumn],
  args: {
    "aria-label": "Draw distance",
    size: "small",
    value: 450,
    min: 50,
    max: 1500,
    step: 10,
    reference: 300,
    recommended: [200, 800],
    onChange: fn(),
    onReset: fn(),
  },
} satisfies Meta<typeof ReferenceSlider>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Reference marked on the track, recommended band on the rail, and a reset beside the readout.
 */
export const Measured: TStory = {};

/**
 * Value outside the recommended range, in the warning colour with the reason on hover.
 */
export const Outside: TStory = {
  args: { value: 1000 },
};

/**
 * Value past the measured useful end, in the error colour, with that part of the rail drawn red.
 */
export const Wasted: TStory = {
  args: { value: 1300, wastedAbove: 1200 },
};

/**
 * Value at the reference, where the reset is hidden.
 */
export const AtReference: TStory = {
  args: { value: 300 },
};

/**
 * Setting without a reference or a recommended range, drawn as a plain slider with its value.
 */
export const Unmeasured: TStory = {
  args: { reference: undefined, recommended: undefined, onReset: undefined },
};

export const Disabled: TStory = {
  args: { disabled: true },
};
