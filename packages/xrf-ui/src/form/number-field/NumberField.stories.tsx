import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { useArgChange, withReadingColumn } from "#/testing/stories";

import { INumberFieldProps, NumberField } from "./NumberField";

function toCommittedArgs(value: number): Partial<INumberFieldProps> {
  return { value };
}

function toTenths(value: number): string {
  return String(Math.round(value * 10) / 10);
}

function NumberFieldStory(args: INumberFieldProps): ReactElement {
  const onCommit = useArgChange(args.onCommit, toCommittedArgs);

  return <NumberField {...args} onCommit={onCommit} />;
}

const meta = {
  title: "Components/Form/NumberField",
  component: NumberField,
  render: NumberFieldStory,
  decorators: [withReadingColumn],
  args: {
    label: "Least x",
    value: -412.5,
    onCommit: fn(),
  },
} satisfies Meta<typeof NumberField>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Field that keeps incomplete text, such as an empty one or a lone `-`, and marks it as an error.
 */
export const Field: TStory = {};

/**
 * Field that rounds a value set from outside to a tenth, as for a level map's distances.
 */
export const Rounded: TStory = {
  args: { value: 12.3456, format: toTenths },
};

export const Disabled: TStory = {
  args: { isDisabled: true },
};
