import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { withViewportPane } from "#/testing/stories";

import { ViewportControls } from "./ViewportControls";

const meta = {
  title: "Components/Media/ViewportControls",
  component: ViewportControls,
  decorators: [withViewportPane],
  args: {
    zoom: { scale: 2, onActualSize: fn() },
    onZoomIn: fn(),
    onZoomOut: fn(),
    onReset: fn(),
  },
} satisfies Meta<typeof ViewportControls>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Controls of a picture, with the scale between the zoom buttons; a click on it returns to one to one.
 */
export const Picture: TStory = {};

/**
 * Controls of a scene, without a scale.
 */
export const Scene: TStory = {
  args: { zoom: undefined },
};
