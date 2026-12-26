import type { Meta, StoryObj } from "@storybook/react-vite";
import { ReactElement } from "react";
import { fn } from "storybook/test";

import { EditorFilterInput } from "#/editor/filter-input";
import { IEditorSearchResultRow } from "#/editor/search-results";
import { DescriptionOutlinedIcon } from "#/icons/description-outlined";
import { withPanelSlot } from "#/testing/stories";
import { Typography } from "#/typography";

import {
  EditorSearchableNavList,
  IEditorSearchableNavListHeading,
  IEditorSearchableNavListProps,
} from "./EditorSearchableNavList";

interface IStoryTexture {
  path: string;
  name: string;
}

const TEXTURES: Array<IStoryTexture> = [
  "act_stalker_bandit",
  "act_stalker_bandit_bump",
  "act_stalker_bandit_2",
  "act_stalker_freedom",
  "act_stalker_freedom_mask",
  "wpn_ak74",
  "wpn_ak74_bump",
  "wpn_svd",
].map((name: string) => ({ path: `textures\\act\\${name}.dds`, name: `${name}.dds` }));

function toSearchText(texture: IStoryTexture): string {
  return texture.path;
}

function toRow(texture: IStoryTexture): IEditorSearchResultRow {
  return {
    id: texture.path,
    label: texture.name,
    description: "textures\\act",
    icon: <DescriptionOutlinedIcon fontSize={"small"} />,
  };
}

/**
 * Renders a plain heading in place of the application's panel header.
 */
function renderHeading(heading: IEditorSearchableNavListHeading): ReactElement {
  return (
    <div className={"flex flex-col gap-2 border-b border-divider px-3 py-2"}>
      <div className={"flex items-baseline justify-between"}>
        <Typography variant={"subtitle2"}>{heading.title}</Typography>
        <Typography className={"text-text-secondary"} variant={"caption"}>
          {heading.count}
        </Typography>
      </div>
      <EditorFilterInput
        ariaLabel={heading.ariaLabel}
        query={heading.query}
        placeholder={heading.placeholder}
        onClear={heading.onClear}
        onKeyDown={heading.onKeyDown}
        onQueryChange={heading.onQueryChange}
      />
    </div>
  );
}

const meta = {
  title: "Components/Editor/EditorSearchableNavList",
  component: EditorSearchableNavList<IStoryTexture>,
  decorators: [withPanelSlot],
  argTypes: {
    items: { control: false },
    sections: { control: false },
  },
  args: {
    title: "Textures",
    searchLabel: "Filter textures",
    resultsLabel: "Matching textures",
    items: TEXTURES,
    toSearchText,
    toRow,
    renderHeading,
    onSelect: fn(),
    children: (
      <Typography className={"block px-3 py-2 text-text-secondary"} variant={"body2"}>
        The texture tree, until something is typed.
      </Typography>
    ),
  },
} satisfies Meta<IEditorSearchableNavListProps<IStoryTexture>>;

export default meta;

type TStory = StoryObj<typeof meta>;

/**
 * Textures ranked by the typed query; the arrow keys and Enter drive the results.
 */
export const Menu: TStory = {};

/**
 * Filtering and navigation without opening a result, as while a read is running.
 */
export const ActivationDisabled: TStory = {
  args: { isActivationDisabled: true },
};

/**
 * Three results at most, with the total counted above them.
 */
export const Limited: TStory = {
  args: { limit: 3 },
};
