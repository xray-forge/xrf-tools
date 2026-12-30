import { IUseRankedSearch, useRankedSearch } from "@xrf/react/ranked-search";
import { Nullable } from "@xrf/types";
import { useCallback, useMemo, useState } from "react";

import { EToolGroupId, EToolStatus, EToolTag, IToolDescriptor, IToolGroup } from "@/core/routing/tool";

import {
  getCatalogEntries,
  getCatalogSummary,
  ICatalogEntry,
  ICatalogGroupFilter,
  ICatalogSection,
  ICatalogTagFilter,
  toCatalogGroupFilters,
  toCatalogSearchText,
  toCatalogSecondaryText,
  toCatalogSections,
  toCatalogTagFilters,
  toRankedSections,
} from "./catalog";

export interface IUseToolCatalogOptions {
  tools: ReadonlyArray<IToolDescriptor>;
  groups: ReadonlyArray<IToolGroup>;
  /** Whether planned tools are included. */
  isDevModeEnabled: boolean;
  /** Called when the user accepts a search result with Enter. */
  onSelect: (entry: ICatalogEntry) => void;
}

export interface IUseToolCatalog {
  /** Number of tools in the current mode with the selected tag, before the group filter and the search. */
  totalCount: number;
  /** One filter per group, counted among the tools with the selected tag. */
  filters: Array<ICatalogGroupFilter>;
  /** Selected group, or null for all groups. */
  selectedGroupId: Nullable<EToolGroupId>;
  onSelectGroup: (groupId: Nullable<EToolGroupId>) => void;
  /** One filter per tag, counted before any filtering. */
  tagFilters: Array<ICatalogTagFilter>;
  /** Selected tag, or null for tools with any tag or none. */
  selectedTag: Nullable<EToolTag>;
  onSelectTag: (tag: Nullable<EToolTag>) => void;
  /** Sections to show: one per visible group, or a single ranked one during a search. */
  sections: Array<ICatalogSection>;
  summary: string;
  search: IUseRankedSearch<ICatalogEntry>;
}

/**
 * Filters the home catalog by tag, group and search.
 *
 * A selected tag or group that becomes unavailable is cleared, and the search is kept.
 *
 * @param options - Catalog inputs and selection behavior.
 * @param options.tools - Tools the catalog offers.
 * @param options.groups - Groups in display order.
 * @param options.isDevModeEnabled - Whether planned tools are included.
 * @param options.onSelect - Receives the accepted result.
 * @returns Filtered catalog, its summary and its controls.
 */
export function useToolCatalog({ tools, groups, isDevModeEnabled, onSelect }: IUseToolCatalogOptions): IUseToolCatalog {
  const [selectedGroupId, setSelectedGroupId] = useState<Nullable<EToolGroupId>>(null);

  const [selectedTag, setSelectedTag] = useState<Nullable<EToolTag>>(null);

  const offeredTools: ReadonlyArray<IToolDescriptor> = useMemo(
    () => (isDevModeEnabled ? tools : tools.filter((tool: IToolDescriptor) => tool.status === EToolStatus.READY)),
    [tools, isDevModeEnabled]
  );

  const tagFilters: Array<ICatalogTagFilter> = useMemo(() => toCatalogTagFilters(offeredTools), [offeredTools]);

  if (selectedTag !== null && !tagFilters.some(({ tag }: ICatalogTagFilter) => tag === selectedTag)) {
    setSelectedTag(null);
  }

  const catalogSections: Array<ICatalogSection> = useMemo(
    () =>
      toCatalogSections(
        selectedTag ? offeredTools.filter((tool: IToolDescriptor) => tool.tag === selectedTag) : offeredTools,
        groups
      ),
    [offeredTools, groups, selectedTag]
  );

  if (selectedGroupId !== null && !catalogSections.some((section) => section.group?.id === selectedGroupId)) {
    setSelectedGroupId(null);
  }

  const visibleSections: Array<ICatalogSection> = useMemo(
    () =>
      selectedGroupId
        ? catalogSections.filter((section: ICatalogSection) => section.group?.id === selectedGroupId)
        : catalogSections,
    [catalogSections, selectedGroupId]
  );

  const searchable: Array<ICatalogEntry> = useMemo(() => getCatalogEntries(visibleSections), [visibleSections]);

  const search: IUseRankedSearch<ICatalogEntry> = useRankedSearch({
    items: searchable,
    toSearchText: toCatalogSearchText,
    toSecondaryText: toCatalogSecondaryText,
    onSelect,
  });

  const sections: Array<ICatalogSection> = useMemo(
    () => (search.isSearching ? toRankedSections(search.results) : visibleSections),
    [search.isSearching, search.results, visibleSections]
  );

  const filters: Array<ICatalogGroupFilter> = useMemo(() => toCatalogGroupFilters(catalogSections), [catalogSections]);

  const summary: string = useMemo(
    () => getCatalogSummary(visibleSections, selectedGroupId),
    [visibleSections, selectedGroupId]
  );

  const onSelectGroup = useCallback((groupId: Nullable<EToolGroupId>) => setSelectedGroupId(groupId), []);

  const onSelectTag = useCallback((tag: Nullable<EToolTag>) => setSelectedTag(tag), []);

  return {
    totalCount: filters.reduce((total: number, filter: ICatalogGroupFilter) => total + filter.count, 0),
    filters,
    selectedGroupId,
    onSelectGroup,
    tagFilters,
    selectedTag,
    onSelectTag,
    sections,
    summary,
    search,
  };
}
