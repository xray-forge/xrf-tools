import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { useArgChange, withPanelSlot } from "#/testing/stories";

import { EditorFilterInput, IEditorFilterInputProps } from "./EditorFilterInput";

function toQueryArgs(query: string): Partial<IEditorFilterInputProps> {
  return { query };
}

function EditorFilterInputStory(args: IEditorFilterInputProps): ReactElement {
  const onQueryChange = useArgChange(args.onQueryChange, toQueryArgs);

  return <EditorFilterInput {...args} onQueryChange={onQueryChange} />;
}

const meta = {
  title: "Components/Editor/EditorFilterInput",
  component: EditorFilterInput,
  render: EditorFilterInputStory,
  decorators: [withPanelSlot],
  args: {
    ariaLabel: "Filter archive entries",
    query: "",
    placeholder: "Filter by path",
    chord: "Ctrl+F",
    onQueryChange: fn(),
  },
} satisfies Meta<typeof EditorFilterInput>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Empty field, with its keyboard shortcut in place of the clear button.
 */
export const Empty: TStory = {};

/**
 * Field with a query, whose clear button returns focus to it.
 */
export const Filtered: TStory = {
  args: { query: "stalker_bandit" },
};

export const WithoutChord: TStory = {
  args: { chord: undefined },
};
