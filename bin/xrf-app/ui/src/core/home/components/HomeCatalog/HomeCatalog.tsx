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
  /** Matches found, which exceeds what the sections hold once the search limit applies. */
  matchCount: number;
  onClear: () => void;
}

interface IHomeCatalogProps extends BaseComponentProps {
  sections: ReadonlyArray<ICatalogSection>;
  view: TCatalogView;
  /** The search the sections answer, or `null` while the whole catalog is on show. */
  search: Nullable<IHomeCatalogSearch>;
  onOpen: (tool: IToolDescriptor) => void;
}

/**
 * The scrolling body of the home screen.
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
          // Quoted, because an unquoted query reads as part of the sentence carrying it.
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
