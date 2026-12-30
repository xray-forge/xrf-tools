import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { KeyboardEvent, ReactElement, RefObject } from "react";

import { ICatalogGroupFilter, ICatalogTagFilter } from "@/core/home/lib";
import { EToolGroupId, EToolTag } from "@/core/routing/tool";
import { TCatalogView } from "@/core/settings/lib/catalog-view";

import { HomeGroupFilters } from "./HomeGroupFilters";
import { HomeSearchField } from "./HomeSearchField";
import { HomeTagFilters } from "./HomeTagFilters";
import { HomeViewToggle } from "./HomeViewToggle";

interface IHomeHeaderProps extends BaseComponentProps {
  filters: ReadonlyArray<ICatalogGroupFilter>;
  /** Search field, which the home screen's shortcut focuses. */
  inputRef: RefObject<Nullable<HTMLInputElement>>;
  query: string;
  /** Selected group, or null for all groups. */
  selectedGroupId: Nullable<EToolGroupId>;
  /** Selected tag, or null for tools with any tag or none. */
  selectedTag: Nullable<EToolTag>;
  tagFilters: ReadonlyArray<ICatalogTagFilter>;
  totalCount: number;
  /** Count of the tools and groups shown, after the group filter. */
  summary: string;
  view: TCatalogView;
  onClear: () => void;
  onKeyDown: (event: KeyboardEvent<HTMLElement>) => void;
  onQueryChange: (query: string) => void;
  onSelectGroup: (groupId: Nullable<EToolGroupId>) => void;
  onSelectTag: (tag: Nullable<EToolTag>) => void;
  onSelectView: (view: TCatalogView) => void;
}

/**
 * Header of the home screen: title, tool counts, search field, group and tag filters, and view switch.
 */
export function HomeHeader({
  "data-testid": dataTestId = "home-header",
  id,
  className,
  filters,
  inputRef,
  query,
  selectedGroupId,
  selectedTag,
  tagFilters,
  totalCount,
  summary,
  view,
  onClear,
  onKeyDown,
  onQueryChange,
  onSelectGroup,
  onSelectTag,
  onSelectView,
}: IHomeHeaderProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("flex shrink-0 flex-col gap-3 border-b border-divider pb-3", className)}
    >
      <div className={"flex items-center gap-4"}>
        <div className={"flex min-w-0 items-baseline gap-2"}>
          <Typography component={"h1"} variant={"h5"}>
            Tools
          </Typography>

          <Typography
            variant={"body2"}
            className={"overflow-hidden text-ellipsis whitespace-nowrap text-text-secondary"}
          >
            {summary}
          </Typography>
        </div>

        <div className={"grow"} />

        <HomeSearchField
          inputRef={inputRef}
          query={query}
          onClear={onClear}
          onKeyDown={onKeyDown}
          onQueryChange={onQueryChange}
        />

        <HomeViewToggle view={view} onSelectView={onSelectView} />
      </div>

      <div className={"flex items-start gap-4"}>
        <HomeGroupFilters
          className={"min-w-0 grow"}
          filters={filters}
          selectedGroupId={selectedGroupId}
          totalCount={totalCount}
          onSelectGroup={onSelectGroup}
        />

        <HomeTagFilters filters={tagFilters} selectedTag={selectedTag} onSelectTag={onSelectTag} />
      </div>
    </div>
  );
}
