import { DescriptionIcon } from "@xrf/ui/icons/description";
import { FolderIcon } from "@xrf/ui/icons/folder";
import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { IVirtualizedTreeIcons } from "@xrf/ui/tree";

import { IArchiveEntry } from "@/core/archive/lib/entry";

/**
 * Icons of the archive tree, constant so the tree receives the same objects on every render.
 */
export const ARCHIVE_TREE_ICONS: IVirtualizedTreeIcons = {
  collapsed: <FolderIcon />,
  expanded: <FolderOpenIcon />,
  leaf: <DescriptionIcon />,
};

export function toSearchText(entry: IArchiveEntry): string {
  return entry.name;
}
