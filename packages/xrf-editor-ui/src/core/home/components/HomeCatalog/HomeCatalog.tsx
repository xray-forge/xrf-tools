import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { SearchOffIcon } from "@xrf/ui/icons/search-off";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { ICatalogSection } from "@/core/home/lib";
import { IToolDescriptor } from "@/core/routing/tool";
import { TCatalogView } from "@/core/settings/lib/catalog-view";

import { HomeCardGrid } from "./HomeCardGrid";
import { HomeRowList } from "./HomeRowList";

export interface IHomeCatalogSearch {
  query: string;
  /** Number of matches, which can exceed the entries shown because of the search limit. */
  matchCount: number;
  onClear: () => void;
}

interface IHomeCatalogProps extends BaseComponentProps {
  sections: ReadonlyArray<ICatalogSection>;
  view: TCatalogView;
  /** Search the sections come from, or null while the whole catalog is shown. */
  search: Nullable<IHomeCatalogSearch>;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * Scrolling body of the home screen.
 */
export function HomeCatalog({
  "data-testid": dataTestId = "home-catalog",
  id,
  className,
  sections,
  view,
  search,
  onOpen,
}: IHomeCatalogProps): ReactElement {
  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("min-h-0 grow [scrollbar-gutter:stable] overflow-y-auto px-6 py-5", className)}
    >
      {search && !sections.length ? (
        <EmptyState
          icon={<SearchOffIcon className={"text-content-state-icon text-text-secondary opacity-55"} />}
          title={"No tools match"}
          // The query is quoted, or it would read as part of the sentence.
          description={`Nothing in the catalog matches "${search.query.trim()}".`}
          action={
            <Button size={"small"} onClick={search.onClear}>
              Clear search
            </Button>
          }
        />
      ) : (
        <>
          {search ? (
            <Typography className={"mb-2 block text-text-secondary"} variant={"caption"}>
              {search.matchCount} {search.matchCount === 1 ? "match" : "matches"}
            </Typography>
          ) : null}

          {view === "rows" ? (
            <HomeRowList sections={sections} onOpen={onOpen} />
          ) : (
            <HomeCardGrid sections={sections} onOpen={onOpen} />
          )}
        </>
      )}
    </div>
  );
}
