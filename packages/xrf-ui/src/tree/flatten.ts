import { ITreeNode } from "./tree-node";

/**
 * Visible row of a flattened tree, carrying the depth and position that nesting would imply.
 */
export interface IFlatTreeRow<T> {
  item: ITreeNode<T>;
  /** Nesting level, zero at the root. */
  depth: number;
  /** Whether the node has children, which gives it a chevron. */
  hasChildren: boolean;
  /** Whether the children are revealed. */
  isExpanded: boolean;
  /** Number of siblings at this level, for `aria-setsize`. */
  setSize: number;
  /** One-based position among the siblings, for `aria-posinset`. */
  posInSet: number;
  /** Id of the enclosing node, or null at the root level. */
  parentId: string | null;
}

/**
 * Flattens the visible part of a tree, depth first, in display order.
 *
 * Only expanded nodes contribute their children.
 *
 * @param items - Root level tree nodes.
 * @param expandedIds - Ids of the expanded nodes.
 * @returns Visible rows in display order.
 */
export function flattenTree<T>(
  items: ReadonlyArray<ITreeNode<T>>,
  expandedIds: ReadonlySet<string>
): Array<IFlatTreeRow<T>> {
  const rows: Array<IFlatTreeRow<T>> = [];

  function walk(siblings: ReadonlyArray<ITreeNode<T>>, depth: number, parentId: string | null): void {
    for (let index = 0; index < siblings.length; index += 1) {
      const item: ITreeNode<T> = siblings[index];
      const children: ReadonlyArray<ITreeNode<T>> = item.children ?? [];
      const hasChildren: boolean = children.length > 0;
      const isExpanded: boolean = hasChildren && expandedIds.has(item.id);

      rows.push({
        item,
        depth,
        hasChildren,
        isExpanded,
        setSize: siblings.length,
        posInSet: index + 1,
        parentId,
      });

      if (isExpanded) {
        walk(children, depth + 1, item.id);
      }
    }
  }

  walk(items, 0, null);

  return rows;
}
