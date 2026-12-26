import { ILogicalPathParts, splitLogicalPath } from "@xrf/path";
import { IEditorSearchResultRow } from "@xrf/ui/editor/search-results";

/**
 * Creates a search result row for a logical path, with its name above its directory.
 *
 * @param path - Logical path, which is also the row's id.
 */
export function toPathSearchRow(path: string): IEditorSearchResultRow {
  const { name, directory }: ILogicalPathParts = splitLogicalPath(path);

  return { id: path, label: name, description: directory ?? undefined };
}
