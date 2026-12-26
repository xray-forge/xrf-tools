import type { Meta, StoryObj } from "@storybook/react-vite";

import { withPanelSlot, withReadingColumn } from "#/testing/stories";

import { EditorPanelProperty } from "./EditorPanelProperty";

const meta = {
  title: "Components/Editor/EditorPanelProperty",
  component: EditorPanelProperty,
  decorators: [withPanelSlot],
  args: {
    label: "Description",
    value: "A bandit in a leather jacket, the first variant.",
  },
} satisfies Meta<typeof EditorPanelProperty>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Label above a full-width value, for a narrow panel.
 */
export const Stacked: TStory = {};

/**
 * Path that wraps after its separators rather than inside a name.
 */
export const Path: TStory = {
  args: { label: "Path", value: "meshes\\actors\\stalker_bandit\\stalker_bandit_1.ogf", isMonospace: true },
};

/**
 * Label in its own column beside the value.
 */
export const Inline: TStory = {
  decorators: [withReadingColumn],
  args: { label: "Geometry", value: "levels\\l01_escape\\level.geom", isMonospace: true, isInline: true },
};

/**
 * Note that qualifies the value, shown below it.
 */
export const WithCaption: TStory = {
  decorators: [withReadingColumn],
  args: { label: "Sectors", value: "38", caption: "Portals join the sectors into one level", isInline: true },
};

/**
 * Value that links outside the application and opens in the system browser.
 */
export const WithLink: TStory = {
  decorators: [withReadingColumn],
  args: {
    label: "Commit",
    value: "f9925387f",
    href: "https://github.com/xray-forge/xrf-tools/commit/f9925387f",
    isMonospace: true,
    isInline: true,
  },
};
