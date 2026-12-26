import { Item, ITEM_CATEGORIES, ItemCategoryEntry } from "@xrf/ipc/types/xrf-item";
import { XrayAsset, XrayLogicalPath } from "@xrf/ipc/types/xrf-vfs";
import { ITreeNode } from "@xrf/ui/tree";

/**
 * Item whose configs name a model, from which its icon can be made.
 */
export interface IVisualItem extends Item {
  visual: XrayLogicalPath;
  /** Whether the browsed roots hold the model. */
  isModelFound: boolean;
}

/**
 * Lists the items that name a model, sorted by section.
 *
 * @param items - Every item of the configs.
 * @param visuals - Every visual of the browsed roots.
 */
export function listVisualItems(
  items: ReadonlyArray<Item>,
  visuals: ReadonlyArray<XrayAsset>
): ReadonlyArray<IVisualItem> {
  const held: ReadonlySet<string> = new Set(visuals.map((asset: XrayAsset) => asset.logicalPath));

  return items
    .flatMap((item: Item): Array<IVisualItem> =>
      item.visual ? [{ ...item, isModelFound: held.has(item.visual), visual: item.visual }] : []
    )
    .sort((left: IVisualItem, right: IVisualItem) => left.section.localeCompare(right.section));
}

/**
 * Builds the item tree, with a row for each category that has items.
 *
 * @param items - Items, in the order each category lists them.
 * @returns Category nodes with their items, whose node id is the section name.
 */
export function toVisualItemTree(items: ReadonlyArray<IVisualItem>): Array<ITreeNode<IVisualItem>> {
  return ITEM_CATEGORIES.map(({ category, label }: ItemCategoryEntry): ITreeNode<IVisualItem> => ({
    children: items
      .filter((item: IVisualItem) => item.category === category)
      .map((item: IVisualItem) => ({ id: item.section, label: item.section, payload: item })),
    // A section name never contains a colon, which separates parents in an LTX header, so the ids do not collide.
    id: `category:${category}`,
    label,
  })).filter((node: ITreeNode<IVisualItem>) => node.children?.length);
}
