import { LtxInventoryFile } from "@xrf/ipc/types/xrf-ltx-inspect";
import { Nullable } from "@xrf/types";
import { DescriptionIcon } from "@xrf/ui/icons/description";
import { FolderIcon } from "@xrf/ui/icons/folder";
import { FolderOpenIcon } from "@xrf/ui/icons/folder-open";
import { ITreeIconDecoration, ITreeNode, IVirtualizedTreeIcons } from "@xrf/ui/tree";

/**
 * Icons of the config tree, created once so every render passes the same ones.
 */
export const CONFIG_TREE_ICONS: IVirtualizedTreeIcons = {
  collapsed: <FolderIcon />,
  expanded: <FolderOpenIcon />,
  leaf: <DescriptionIcon />,
};

const ENTRY_POINT_DECORATION: ITreeIconDecoration = {
  color: "primary.main",
  title: "Entry point: nothing includes it, so it resolves on its own",
};

const SCHEMA_FILE_DECORATION: ITreeIconDecoration = {
  color: "secondary.main",
  title: "Schema file: what the sections that take its schemas may hold",
};

const ATTACHMENT_DECORATION: ITreeIconDecoration = {
  color: "success.main",
  title: "Patch file: it changes another config rather than standing on its own",
};

/**
 * Returns the icon tint of a tree row by its config's role in the project.
 *
 * @param item - Row to draw.
 * @returns Tint and title of the icon, or null for the neutral colour.
 */
export function decorateConfigIcon(item: ITreeNode<LtxInventoryFile>): Nullable<ITreeIconDecoration> {
  // Switched on the role's kind, so a role added to the inventory fails to compile here.
  switch (item.payload?.role.kind) {
    case "entryPoint":
      return ENTRY_POINT_DECORATION;

    case "schemaFile":
      return SCHEMA_FILE_DECORATION;

    case "attachment":
      return ATTACHMENT_DECORATION;

    case "included":
      return null;

    // A directory row has no config.
    case undefined:
      return null;
  }
}
