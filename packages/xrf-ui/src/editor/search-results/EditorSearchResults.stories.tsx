import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { DescriptionOutlinedIcon } from "#/icons/description-outlined";
import { useArgChange, withPanelSlot } from "#/testing/stories";

import { EditorSearchResults, IEditorSearchResultRow, IEditorSearchResultsProps } from "./EditorSearchResults";

const TEXTURE_MATCHES: Array<IEditorSearchResultRow> = [
  "act_stalker_bandit.dds",
  "act_stalker_bandit_bump.dds",
  "act_stalker_bandit_bump#.dds",
  "act_stalker_bandit_2.dds",
  "act_stalker_bandit_3.dds",
  "act_stalker_bandit_4.dds",
  "act_stalker_bandit_head.dds",
  "act_stalker_bandit_mask.dds",
].map((name: string) => ({
  id: `textures\\act\\${name}`,
  label: name,
  description: "textures\\act",
  icon: <DescriptionOutlinedIcon fontSize={"small"} />,
}));

function toHoveredArgs(activeIndex: number): Partial<IEditorSearchResultsProps<IEditorSearchResultRow>> {
  return { activeIndex };
}

function EditorSearchResultsStory(args: IEditorSearchResultsProps<IEditorSearchResultRow>): ReactElement {
  const onHoverIndex = useArgChange(args.onHoverIndex, toHoveredArgs);

  return <EditorSearchResults<IEditorSearchResultRow> {...args} onHoverIndex={onHoverIndex} />;
}

const meta = {
  title: "Components/Editor/EditorSearchResults",
  component: EditorSearchResults<IEditorSearchResultRow>,
  render: EditorSearchResultsStory,
  decorators: [withPanelSlot],
  argTypes: {
    rows: { control: false },
  },
  args: {
    ariaLabel: "Matching textures",
    emptyLabel: "No texture matches 'stalker_bandit'.",
    rows: TEXTURE_MATCHES,
    total: TEXTURE_MATCHES.length,
    activeIndex: 0,
    onHoverIndex: fn(),
    onSelect: fn(),
  },
} satisfies Meta<IEditorSearchResultsProps<IEditorSearchResultRow>>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Results with the hovered row active, as the arrow keys would make it.
 */
export const Results: TStory = {};

/**
 * More matches than the limit, counted above the rows.
 */
export const Limited: TStory = {
  args: { total: 1_204 },
};

/**
 * Results of an older query, with a progress bar above them.
 */
export const Stale: TStory = {
  args: { isStale: true },
};

/**
 * Empty list of an older query, which shows only the progress bar.
 */
export const StaleEmpty: TStory = {
  args: { rows: [], total: 0, isStale: true },
};

export const Empty: TStory = {
  args: { rows: [], total: 0 },
};

/**
 * Results that cannot be chosen while a read is running.
 */
export const Disabled: TStory = {
  args: { isDisabled: true },
};
