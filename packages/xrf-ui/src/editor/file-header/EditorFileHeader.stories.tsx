import type { Meta, StoryObj } from "@storybook/react-vite";
import { fn } from "storybook/test";

import { EditorIconAction } from "#/editor/icon-action";
import { ContentCopyIcon } from "#/icons/content-copy";
import { MapIcon } from "#/icons/map";
import { withReadingCard } from "#/testing/stories";

import { EditorFileHeader } from "./EditorFileHeader";

const meta = {
  title: "Components/Editor/EditorFileHeader",
  component: EditorFileHeader,
  decorators: [withReadingCard],
  args: {
    name: "config\\weapons\\w_ak74.ltx",
    caption: "4.2 KB",
    onClose: fn(),
  },
} satisfies Meta<typeof EditorFileHeader>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Full engine path with a caption beside it and the close action last.
 */
export const Default: TStory = {};

export const WithActions: TStory = {
  args: {
    actions: (
      <EditorIconAction
        label={"Copy path"}
        description={"Copy the file's path"}
        icon={<ContentCopyIcon />}
        onClick={fn()}
      />
    ),
  },
};

/**
 * Subject that is not a file, with its own icon and close label.
 */
export const Level: TStory = {
  args: {
    name: "l01_escape",
    caption: "1,204 spawn objects",
    icon: <MapIcon className={"text-text-secondary"} fontSize={"small"} />,
    closeLabel: "Close level",
    closeDescription: "Clear the selection and close this level",
  },
};

/**
 * Surface that opened a single subject, so it has no close action.
 */
export const WithoutClose: TStory = {
  args: { onClose: undefined },
};
