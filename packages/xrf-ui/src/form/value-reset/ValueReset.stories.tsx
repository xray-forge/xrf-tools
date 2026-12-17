import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { withPopoverSurface } from "#/testing/stories";

import { ValueReset } from "./ValueReset";

const meta = {
  title: "Components/Form/ValueReset",
  component: ValueReset,
  decorators: [withPopoverSurface],
  args: { label: "Reset to default: 14°", onReset: fn() },
} satisfies Meta<typeof ValueReset>;

export default meta;

type TStory = StoryObj<typeof meta>;

export const Default: TStory = {};

export const Disabled: TStory = { args: { isDisabled: true } };
