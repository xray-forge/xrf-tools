import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { LayersIcon } from "#/icons/layers";
import { useArgChange, withFrameStrip } from "#/testing/stories";

import { EditorViewToggle, IEditorViewToggleProps } from "./EditorViewToggle";

/**
 * Returns the args with the toggle flipped, since the handler receives no value.
 */
function toToggledArgs({ isOn }: IEditorViewToggleProps): Partial<IEditorViewToggleProps> {
  return { isOn: !isOn };
}

function EditorViewToggleStory(args: IEditorViewToggleProps): ReactElement {
  const onToggle = useArgChange(args.onToggle, toToggledArgs);

  return <EditorViewToggle {...args} onToggle={onToggle} />;
}

const meta = {
  title: "Components/Editor/EditorViewToggle",
  component: EditorViewToggle,
  render: EditorViewToggleStory,
  decorators: [withFrameStrip],
  args: {
    label: "Alpha channel",
    description: "Draw the texture's alpha channel over a checkerboard",
    icon: <LayersIcon />,
    isOn: true,
    onToggle: fn(),
  },
} satisfies Meta<typeof EditorViewToggle>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Toggle that is on; its accessible name is the same when off.
 */
export const On: TStory = {};

export const Off: TStory = {
  args: { isOn: false },
};

/**
 * Unavailable toggle whose tooltip gives the reason.
 */
export const Unavailable: TStory = {
  args: { isOn: false, isDisabled: true, unavailableTitle: "ston_beton05.dds has no alpha channel" },
};
