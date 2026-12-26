import { IUseRankedSearch, IUseRankedSearchOptions, useRankedSearch } from "@xrf/react/ranked-search";
import { KeyboardEvent, ReactElement, ReactNode, useCallback, useMemo } from "react";

import { EditorNavList, IEditorNavListItem } from "#/editor/nav-list";
import { EditorSearchResults, IEditorSearchResultRow } from "#/editor/search-results";
import { BaseComponentProps } from "#/element-types";

/**
 * Content of the list's heading: a title and the filter field.
 */
export interface IEditorSearchableNavListHeading {
  /** Name of the listed items. */
  title: string;
  /** Number of items before filtering. */
  count: number;
  query: string;
  placeholder: string;
  /** Accessible name of the field. */
  ariaLabel: string;
  onClear: () => void;
  /** Drives the result list from the field; absent while the query is empty. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
  onQueryChange: (query: string) => void;
}

type TEditorSearchableNavListRow<T> = IEditorSearchResultRow & { item: T };

export interface IEditorSearchableNavListProps<T> extends BaseComponentProps, IUseRankedSearchOptions<T> {
  title: string;
  searchLabel: string;
  resultsLabel: string;
  placeholder?: string;
  /** Whether results cannot be opened; filtering and navigation still work. */
  isActivationDisabled?: boolean;
  /** Creates the result row of an item. */
  toRow: (item: T) => IEditorSearchResultRow;
  onSelect: (item: T) => void;
  /** Renders the heading and its filter field in the owner's panel header. */
  renderHeading: (heading: IEditorSearchableNavListHeading) => ReactNode;
  /** Filters or controls beneath the heading. */
  header?: ReactNode;
  /** Section list shown while the query is empty, as `children` are. */
  sections?: Array<IEditorNavListItem>;
  children?: ReactNode;
}

/**
 * Navigation list with a filter field in its heading.
 *
 * A query replaces the default content with ranked results, driven by the arrow keys and Enter.
 */
export function EditorSearchableNavList<T>({
  "data-testid": dataTestId,
  id,
  className,
  title,
  searchLabel,
  resultsLabel,
  placeholder = searchLabel,
  isActivationDisabled = false,
  items,
  toSearchText,
  toSecondaryText,
  limit,
  toRow,
  onSelect,
  renderHeading,
  header,
  sections,
  children,
}: IEditorSearchableNavListProps<T>): ReactElement {
  const onSelectResult = useCallback(
    (item: T) => {
      if (!isActivationDisabled) {
        onSelect(item);
      }
    },
    [isActivationDisabled, onSelect]
  );

  const search: IUseRankedSearch<T> = useRankedSearch({
    items,
    toSearchText,
    toSecondaryText,
    limit,
    onSelect: onSelectResult,
  });
  const rows: Array<TEditorSearchableNavListRow<T>> = useMemo(
    () => search.results.map((item: T) => ({ ...toRow(item), item })),
    [search.results, toRow]
  );

  const onSelectRow = useCallback((row: TEditorSearchableNavListRow<T>) => onSelectResult(row.item), [onSelectResult]);

  return (
    <EditorNavList
      data-testid={dataTestId}
      id={id}
      className={className}
      header={
        <>
          {renderHeading({
            title,
            count: items.length,
            query: search.query,
            placeholder,
            ariaLabel: searchLabel,
            onClear: search.clear,
            onKeyDown: search.isSearching ? search.onInputKeyDown : undefined,
            onQueryChange: search.setQuery,
          })}
          {header}
        </>
      }
      sections={search.isSearching ? undefined : sections}
    >
      {search.isSearching ? (
        <EditorSearchResults
          ariaLabel={resultsLabel}
          emptyLabel={`No ${title.toLowerCase()} match ${search.query.trim()}.`}
          rows={rows}
          total={search.total}
          activeIndex={search.activeIndex}
          isStale={search.isStale}
          isDisabled={isActivationDisabled}
          onHoverIndex={search.setActiveIndex}
          onSelect={onSelectRow}
        />
      ) : (
        children
      )}
    </EditorNavList>
  );
}
