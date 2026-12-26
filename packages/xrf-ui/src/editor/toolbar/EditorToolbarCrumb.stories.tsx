import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { withFrameStrip } from "#/testing/stories";

import { EditorToolbarCrumb } from "./EditorToolbarCrumb";

const meta = {
  title: "Components/Editor/EditorToolbarCrumb",
  component: EditorToolbarCrumb,
  decorators: [withFrameStrip],
  args: {
    label: "Archives",
    accessibleName: "Back to Archives",
    hint: "Back to Archives, closing what is open",
    onClick: fn(),
  },
} satisfies Meta<typeof EditorToolbarCrumb>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Crumb that returns to the tool and closes the open subject.
 */
export const Interactive: TStory = {};

/**
 * Crumb without `onClick`, which is plain text.
 */
export const Inert: TStory = {
  args: { onClick: undefined, accessibleName: undefined, hint: undefined },
};

/**
 * Disabled crumb of a busy tool.
 */
export const Busy: TStory = {
  args: { isDisabled: true },
};
