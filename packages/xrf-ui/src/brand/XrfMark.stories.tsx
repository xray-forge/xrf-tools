import type { Meta, StoryObj } from "@storybook/react-vite";

import { withFrameStrip } from "#/testing/stories";

import { XrfMark } from "./XrfMark";

const meta = {
  title: "Components/Brand/XrfMark",
  component: XrfMark,
  decorators: [withFrameStrip],
  argTypes: {
    core: { control: "inline-radio", options: ["optimized", "development", "local"] },
    size: { control: { type: "range", min: 12, max: 128, step: 4 } },
  },
  args: {
    core: "optimized",
    size: 16,
  },
} satisfies Meta<typeof XrfMark>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Core of a release build, at the caption's size.
 */
export const Optimized: TStory = {};

/**
 * Core of a continuous-integration build.
 */
export const Development: TStory = {
  args: { core: "development" },
};

/**
 * Core of a local build.
 */
export const Local: TStory = {
  args: { core: "local" },
};

/**
 * Larger mark, named for assistive technology because no label sits beside it.
 */
export const Titled: TStory = {
  args: { size: 96, title: "xrf" },
};
