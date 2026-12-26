import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { EditorPopoverSwitchRow } from "#/editor/popover-row";
import { GridOnIcon } from "#/icons/grid-on";
import { useArgChange, withFrameStrip } from "#/testing/stories";

import { EditorPopoverToggle, IEditorPopoverToggleProps } from "./EditorPopoverToggle";

const GRID_SETTINGS: ReactElement = (
  <>
    <EditorPopoverSwitchRow label={"Minor lines"} isChecked={true} onChange={fn()} />
    <EditorPopoverSwitchRow label={"Axes"} isChecked={false} onChange={fn()} />
  </>
);

/**
 * Returns the args with the toggle flipped, since the handler receives no value.
 */
function toToggledArgs({ isOn }: IEditorPopoverToggleProps): Partial<IEditorPopoverToggleProps> {
  return { isOn: !isOn };
}

function EditorPopoverToggleStory(args: IEditorPopoverToggleProps): ReactElement {
  const onToggle = useArgChange(args.onToggle, toToggledArgs);

  return <EditorPopoverToggle {...args} onToggle={onToggle} />;
}

const meta = {
  title: "Components/Editor/EditorPopoverToggle",
  component: EditorPopoverToggle,
  render: EditorPopoverToggleStory,
  decorators: [withFrameStrip],
  args: {
    label: "Grid",
    description: "Ground grid",
    icon: <GridOnIcon />,
    isOn: true,
    toggleLabel: "Show grid",
    children: GRID_SETTINGS,
    onToggle: fn(),
  },
} satisfies Meta<typeof EditorPopoverToggle>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Toggle that flips on a click and opens its settings on a right click.
 */
export const On: TStory = {};

export const Off: TStory = {
  args: { isOn: false },
};

/**
 * Toggle whose settings have no effect now, with the reason in their place.
 */
export const Locked: TStory = {
  args: { lockedReason: "The grid draws only in the top view." },
};

/**
 * Toggle that cannot be flipped; a click opens the popover, which gives the reason.
 */
export const Disabled: TStory = {
  args: { isDisabled: true, description: "Nothing is loaded to draw a grid under" },
};
