import { EPathEntryKind, isUnderPathPrefix } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { IPathTreeItem, parsePathTree, toDirectoryItemId, toFileItemId } from "@xrf/ui/tree";

import { IArchiveEntry } from "./entry";
import { TArchiveSelection } from "./selection";

/**
 * Returns whether extracting a directory writes a browsed file.
 *
 * It mirrors `ArchiveUnpacker::extract_directory` and `XrayWorldExtractor::extract_directory`, which skip directory
 * records and match whole path segments, so `configs` does not match `configs_backup`.
 *
 * @param descriptor - Browsed entry to test.
 * @param prefix - Engine path of the directory; empty matches everything.
 */
export function isUnderArchiveDirectory(descriptor: IArchiveEntry, prefix: string): boolean {
  return !descriptor.isDirectory && isUnderPathPrefix(descriptor.name, prefix);
}

export type IArchiveTreeItem = IPathTreeItem<IArchiveEntry>;

/**
 * Builds the explorer tree of a subject's files, directories first.
 *
 * @param files - Browsed entries, each attached to its leaf.
 * @param separator - Separator of the engine paths.
 * @returns Sorted root items.
 */
export function parseTree(files: Array<IArchiveEntry>, separator: string): Array<IArchiveTreeItem> {
  return parsePathTree(
    files.map((entry: IArchiveEntry) => ({ path: entry.name, payload: entry })),
    separator
  );
}

/**
 * Returns the tree node id of the explorer's selection.
 *
 * @param selection - Current selection.
 * @returns Id of the selected row, or null when nothing is selected.
 */
export function toArchiveSelectionItemId(selection: TArchiveSelection): Nullable<string> {
  switch (selection.kind) {
    case EPathEntryKind.FILE:
      return toFileItemId(selection.entry.name);

    case EPathEntryKind.DIRECTORY:
      return toDirectoryItemId(selection.path);

    default:
      return null;
  }
}
