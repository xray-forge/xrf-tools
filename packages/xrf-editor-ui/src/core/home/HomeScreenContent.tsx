import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement, useCallback, useMemo, useRef } from "react";
import { NavigateFunction, useNavigate } from "react-router-dom";

import { PRODUCT_NAME } from "@/core/configs";
import { IToolDescriptor, IToolGroup } from "@/core/routing/tool";
import { useSearchFocusTarget } from "@/core/search/lib";
import { SettingsService } from "@/core/settings/services/settings.service";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";

import { HomeCatalog, IHomeCatalogSearch } from "./components/HomeCatalog";
import { HomeHeader } from "./components/HomeHeader";
import { ICatalogEntry, IUseToolCatalog, useToolCatalog } from "./lib";

export interface IHomeScreenProps extends BaseComponentProps {
  tools: ReadonlyArray<IToolDescriptor>;
  groups: ReadonlyArray<IToolGroup>;
}

/**
 * Content of the home screen, inside the container that provides its services.
 */
export function HomeScreenContent({
  "data-testid": dataTestId = "home-screen",
  id,
  className,
  tools,
  groups,
}: IHomeScreenProps): ReactElement {
  const settingsService: SettingsService = useInjection(SettingsService);

  const navigate: NavigateFunction = useNavigate();

  const searchInputRef = useRef<Nullable<HTMLInputElement>>(null);

  const onOpen = useCallback(
    (tool: IToolDescriptor) => {
      navigate(tool.path, { replace: true });
    },
    [navigate]
  );

  const onSelectResult = useCallback(({ tool }: ICatalogEntry) => onOpen(tool), [onOpen]);

  const catalog: IUseToolCatalog = useToolCatalog({
    tools,
    groups,
    isDevModeEnabled: settingsService.isDevModeEnabled,
    onSelect: onSelectResult,
  });

  const search: Nullable<IHomeCatalogSearch> = useMemo(
    () =>
      catalog.search.isSearching
        ? { query: catalog.search.query, matchCount: catalog.search.total, onClear: catalog.search.clear }
        : null,
    [catalog.search.isSearching, catalog.search.query, catalog.search.total, catalog.search.clear]
  );

  useSearchFocusTarget(searchInputRef);

  return (
    <EditorLayout
      data-testid={dataTestId}
      id={id}
      className={className}
      toolbar={<EditorToolbar title={PRODUCT_NAME} />}
    >
      <div className={"flex h-full min-h-0 w-full flex-col"}>
        <div className={"shrink-0 px-6 pt-6"}>
          <HomeHeader
            filters={catalog.filters}
            inputRef={searchInputRef}
            query={catalog.search.query}
            selectedGroupId={catalog.selectedGroupId}
            selectedTag={catalog.selectedTag}
            summary={catalog.summary}
            tagFilters={catalog.tagFilters}
            totalCount={catalog.totalCount}
            view={settingsService.catalogView}
            onClear={catalog.search.clear}
            onKeyDown={catalog.search.onInputKeyDown}
            onQueryChange={catalog.search.setQuery}
            onSelectGroup={catalog.onSelectGroup}
            onSelectTag={catalog.onSelectTag}
            onSelectView={settingsService.setCatalogView}
          />
        </div>

        <HomeCatalog sections={catalog.sections} view={settingsService.catalogView} search={search} onOpen={onOpen} />
      </div>
    </EditorLayout>
  );
}
