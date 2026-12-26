import { formatCount } from "@xrf/format";
import { TranslationFile } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";
import { IEditorNavListItem } from "@xrf/ui/editor/nav-list";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";
import { CircleIcon } from "@xrf/ui/icons/circle";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import { ReactElement, useCallback, useMemo } from "react";

import { EditorSearchableNavList } from "@/core/shell/chrome/EditorSearchableNavList";

/**
 * File of the menu, with the data its row and the search need.
 */
interface IFileEntry {
  name: string;
  entryCount: number;
  isChanged: boolean;
}

/**
 * Creates the row of a file, the same in the list and in search results.
 */
function toFileRow(entry: IFileEntry): IEditorSearchResultRow {
  return {
    id: entry.name,
    label: entry.name,
    description: `${formatCount(entry.entryCount)} entries`,
    // The 8 px dot fits no step of the type scale, so its size is a raw value.
    icon: entry.isChanged ? (
      <CircleIcon aria-label={"Unsaved changes"} className={"text-badge text-warning"} />
    ) : undefined,
  };
}

export interface ITranslationsFilesMenuProps {
  files: Record<string, TranslationFile>;
  /** Files with unsaved changes. */
  changedFiles: ReadonlyArray<string>;
  selected: Nullable<string>;
  onSelect: (file: string) => void;
}

export function TranslationsFilesMenu({
  files,
  changedFiles,
  selected,
  onSelect,
}: ITranslationsFilesMenuProps): ReactElement {
  const entries: Array<IFileEntry> = useMemo(
    () =>
      Object.entries(files).map(([name, file]: [string, TranslationFile]) => ({
        name,
        entryCount: Object.keys(file.entries).length,
        isChanged: changedFiles.includes(name),
      })),
    [changedFiles, files]
  );

  const sections: Array<IEditorNavListItem> = entries.map((entry: IFileEntry) => ({
    ...toFileRow(entry),
    isSelected: entry.name === selected,
    onClick: () => onSelect(entry.name),
  }));

  const toFileSearchText = useCallback((entry: IFileEntry): string => entry.name, []);

  return (
    <EditorSearchableNavList
      title={"Files"}
      searchLabel={"Filter translation files"}
      placeholder={"Filter files"}
      resultsLabel={"Translation file search results"}
      items={entries}
      toSearchText={toFileSearchText}
      toRow={toFileRow}
      onSelect={(entry) => onSelect(entry.name)}
      sections={sections}
    >
      {entries.length ? null : <EmptyListing label={"No translation files found."} />}
    </EditorSearchableNavList>
  );
}
