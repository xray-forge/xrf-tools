import type { Meta, StoryObj } from "@storybook/react-vite";

import { withViewportPane } from "#/testing/stories";

import { ViewportOverlay } from "./ViewportOverlay";

const meta = {
  title: "Components/Media/ViewportOverlay",
  component: ViewportOverlay,
  decorators: [withViewportPane],
  args: {
    corner: "top-left",
    children: "60 fps · 16.6 ms",
  },
} satisfies Meta<typeof ViewportOverlay>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Frame timings, in the level viewer's corner for them.
 */
export const TopLeft: TStory = {};

/**
 * Camera coordinates, in the level viewer's corner for them.
 */
export const BottomRight: TStory = {
  args: { corner: "bottom-right", children: "x 112.4  y 3.1  z -48.0" },
};

/**
 * Readout of several lines, as for a picked object.
 */
export const Lines: TStory = {
  args: {
    corner: "bottom-left",
    children: (
      <>
        <div>esc_stalker_bandit_0003</div>
        <div>stalker · physic_object</div>
      </>
    ),
  },
};
