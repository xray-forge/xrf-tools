import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { ArchiveIcon } from "#/icons/archive";
import { withFrameStrip } from "#/testing/stories";

import { RailButton } from "./RailButton";

const meta = {
  title: "Components/Shell/RailButton",
  component: RailButton,
  decorators: [withFrameStrip],
  argTypes: {
    appearance: { control: "inline-radio", options: ["gradient", "primary", "secondary"] },
    tooltipPlacement: { control: "inline-radio", options: ["right", "left"] },
  },
  args: {
    label: "Archives",
    description: "Unpack, pack and browse the game's archives",
    icon: <ArchiveIcon />,
    onClick: fn(),
  },
} satisfies Meta<typeof RailButton>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Icon filled with the gradient from the primary to the secondary colour.
 */
export const Rest: TStory = {};

/**
 * Selected button, in the selected state's colour instead of the gradient.
 */
export const Selected: TStory = {
  args: { isSelected: true },
};

export const Primary: TStory = {
  args: { appearance: "primary" },
};

/**
 * Disabled button, whose tooltip gives the reason.
 */
export const Disabled: TStory = {
  args: { isDisabled: true, description: "Open a game folder first" },
};
