import { EPathEntryKind, LOGICAL_PATH_SEPARATOR } from "@xrf/path";
import { Nullable, Optional } from "@xrf/types";

import { ITreeNode } from "./tree-node";

/**
 * Prefixes of node ids, which tell directories from files.
 *
 * Build and read ids with the functions of this module instead of spelling the prefixes.
 */
export const TREE_ITEM_ID = {
  directory: "directory:",
  file: "file:",
} as const;

/**
 * Id of the synthetic root, which represents the whole tree.
 */
export const TREE_ROOT_ID: string = `${TREE_ITEM_ID.directory}~`;

/**
 * Builds the node id of a file.
 *
 * @param path - Path of the file.
 * @returns Node id, as `parsePathTree` assigns it.
 */
export function toFileItemId(path: string): string {
  return `${TREE_ITEM_ID.file}${path}`;
}

/**
 * Builds the node id of a directory.
 *
 * @param path - Path of the directory, or an empty string for the synthetic root.
 * @returns Node id, as `parsePathTree` assigns it.
 */
export function toDirectoryItemId(path: string): string {
  return path ? `${TREE_ITEM_ID.directory}${path}` : TREE_ROOT_ID;
}

/**
 * Returns the path of a file node.
 *
 * @param itemId - Selected node id, or null when nothing is selected.
 * @returns The path, or null when the id is not a file's.
 */
export function getFileItemPath(itemId: Nullable<string>): Nullable<string> {
  return itemId?.startsWith(TREE_ITEM_ID.file) ? itemId.slice(TREE_ITEM_ID.file.length) : null;
}

/**
 * Returns the path of a directory node.
 *
 * @param itemId - Selected node id, or null when nothing is selected.
 * @returns The path, empty for the synthetic root, or null when the id is not a directory's.
 */
export function getDirectoryItemPath(itemId: Nullable<string>): Nullable<string> {
  if (!itemId?.startsWith(TREE_ITEM_ID.directory)) {
    return null;
  }

  const path: string = itemId.slice(TREE_ITEM_ID.directory.length);

  return path === "~" ? "" : path;
}

/**
 * Lists the directories above a node, which must be expanded to reveal it.
 *
 * @param itemId - Node id to start from.
 * @returns Directory node ids from the outermost to the parent, without the synthetic root. Empty when the id holds no
 *   path, such as a bone's.
 */
export function getAncestorDirectoryIds(itemId: Nullable<string>): Array<string> {
  const path: Nullable<string> = getFileItemPath(itemId) ?? getDirectoryItemPath(itemId);

  if (!path) {
    return [];
  }

  const segments: Array<string> = path.split(LOGICAL_PATH_SEPARATOR);

  // Drops the last segment, which is the node itself.
  return segments
    .slice(0, -1)
    .map((_: string, index: number) => toDirectoryItemId(segments.slice(0, index + 1).join(LOGICAL_PATH_SEPARATOR)));
}

/**
 * Directory node of a path tree.
 */
export interface IPathDirectoryTreeItem<T> extends ITreeNode<T> {
  id: string;
  label: string;
  path: string;
  kind: EPathEntryKind.DIRECTORY;
  children: Array<IPathTreeItem<T>>;
}

/**
 * File node of a path tree, with the caller's payload.
 */
export interface IPathFileTreeItem<T> extends ITreeNode<T> {
  id: string;
  label: string;
  path: string;
  kind: EPathEntryKind.FILE;
  payload: T;
}

export type IPathTreeItem<T> = IPathDirectoryTreeItem<T> | IPathFileTreeItem<T>;

/**
 * Builds a tree of directories and files from separated paths.
 *
 * @param entries - Paths to add, each with the payload of its file node.
 * @param separator - Separator of the paths, also used in the node paths.
 * @returns Sorted root-level nodes, directories before files.
 */
export function parsePathTree<T>(
  entries: Array<{ path: string; payload: T }>,
  separator: string
): Array<IPathTreeItem<T>> {
  const root: IPathDirectoryTreeItem<T> = {
    id: TREE_ROOT_ID,
    label: "root",
    path: "",
    kind: EPathEntryKind.DIRECTORY,
    children: [],
  };

  for (const entry of entries) {
    appendPath(root, entry.path.split(separator), entry.payload, separator);
  }

  sortTree(root.children);

  return root.children;
}

/**
 * Appends one path to a mutable directory tree.
 *
 * @param parent - Directory node that receives the next path segment.
 * @param remainingPath - Path segments still to add, consumed by the call.
 * @param payload - Payload of the resulting file node.
 * @param separator - Separator that joins the node paths.
 */
function appendPath<T>(
  parent: IPathDirectoryTreeItem<T>,
  remainingPath: Array<string>,
  payload: T,
  separator: string
): void {
  const name: Optional<string> = remainingPath.shift();

  if (!name) {
    return;
  }

  const path: string = parent.path ? `${parent.path}${separator}${name}` : name;

  if (!remainingPath.length) {
    parent.children.push({ id: toFileItemId(path), label: name, path, kind: EPathEntryKind.FILE, payload });

    return;
  }

  const existing: Optional<IPathTreeItem<T>> = parent.children.find(
    (child: IPathTreeItem<T>) => child.kind === EPathEntryKind.DIRECTORY && child.label === name
  );
  const directory: IPathDirectoryTreeItem<T> =
    existing?.kind === EPathEntryKind.DIRECTORY
      ? existing
      : { id: `${TREE_ITEM_ID.directory}${path}`, label: name, path, kind: EPathEntryKind.DIRECTORY, children: [] };

  if (!existing) {
    parent.children.push(directory);
  }

  appendPath(directory, remainingPath, payload, separator);
}

/**
 * Sorts a mutable tree recursively, with directories before files and labels in locale order.
 *
 * @param items - Tree items to sort in place.
 */
function sortTree<T>(items: Array<IPathTreeItem<T>>): void {
  for (const item of items) {
    if (item.kind === EPathEntryKind.DIRECTORY) {
      sortTree(item.children);
    }
  }

  items.sort((first: IPathTreeItem<T>, second: IPathTreeItem<T>) => {
    if (first.kind !== second.kind) {
      return first.kind === EPathEntryKind.DIRECTORY ? -1 : 1;
    }

    return first.label.localeCompare(second.label);
  });
}
