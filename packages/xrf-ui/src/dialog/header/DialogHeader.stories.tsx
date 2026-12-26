import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { ArchiveIcon } from "#/icons/archive";
import { withReadingCard } from "#/testing/stories";

import { DialogHeader } from "./DialogHeader";

const meta = {
  title: "Components/Dialog/DialogHeader",
  component: DialogHeader,
  decorators: [withReadingCard],
  args: {
    title: "Pack gamedata",
    titleId: "pack-gamedata-title",
    icon: <ArchiveIcon fontSize={"small"} />,
    onClose: fn(),
  },
} satisfies Meta<typeof DialogHeader>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Decorative icon, the heading that labels the dialog, and a named close action.
 */
export const Default: TStory = {};

/**
 * No close action, since the dialog's own actions already dismiss it.
 */
export const WithoutClose: TStory = {
  args: { icon: undefined, onClose: undefined },
};

/**
 * Long title that wraps instead of pushing the close action out.
 */
export const LongTitle: TStory = {
  args: { title: "Replace textures\\act\\act_stalker_bandit_bump#.dds in resources.db1" },
};
