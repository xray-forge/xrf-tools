import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { useArgChange, withPopoverSurface } from "#/testing/stories";

import { EditorPopoverVectorRow, IEditorPopoverVectorRowProps } from "./EditorPopoverVectorRow";

function toValueArgs(value: Array<number>): Partial<IEditorPopoverVectorRowProps> {
  return { value };
}

function EditorPopoverVectorRowStory(args: IEditorPopoverVectorRowProps): ReactElement {
  const onChange = useArgChange(args.onChange, toValueArgs);

  return <EditorPopoverVectorRow {...args} onChange={onChange} />;
}

const meta = {
  title: "Components/Editor/EditorPopoverVectorRow",
  component: EditorPopoverVectorRow,
  render: EditorPopoverVectorRowStory,
  decorators: [withPopoverSurface],
  args: {
    label: "Wind direction",
    description: "wind_direction",
    value: [0.6, 0, -0.8],
    onChange: fn(),
  },
} satisfies Meta<typeof EditorPopoverVectorRow>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Vector whose components are typed without clamping.
 */
export const Vector: TStory = {};

/**
 * Colour brighter than one: the swatch clamps it, the intensity scales it, and the swatch opens a picker.
 */
export const Color: TStory = {
  args: { label: "Sun colour", description: "sun_color", value: [2.4, 1.9, 1.2], isColor: true },
};

/**
 * Value that differs from its default, with a reset button by the label.
 */
export const Resettable: TStory = {
  args: { label: "Colour", value: [1, 0.7, 0.4], isColor: true, onReset: fn(), resetLabel: "Reset to default" },
};

/**
 * Colour with a fourth component, which the picker and the intensity leave unchanged.
 */
export const ColorWithAlpha: TStory = {
  args: { label: "Fog colour", description: "fog_color", value: [0.42, 0.45, 0.5, 1], isColor: true },
};
