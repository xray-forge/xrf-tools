import { Item, ITEM_CATEGORIES, ItemCategoryEntry } from "@xrf/ipc/types/xrf-item";
import { XrayAsset, XrayLogicalPath } from "@xrf/ipc/types/xrf-vfs";
import { ITreeNode } from "@xrf/ui/tree";

/** An item of the configs that names a model, which its icon can be made from. */
export interface IVisualItem extends Item {
  visual: XrayLogicalPath;
  /** Whether the browsed roots hold that model. */
  isModelFound: boolean;
}

/**
 * @param items - Every item of the configs.
 * @param visuals - Every model of the browsed roots.
 * @returns Those naming a model, by section name.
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
 * @param items - Items in the order each category lists them.
 * @returns A row for each category there are items of, holding theirs, each named by its section.
 */
export function toVisualItemTree(items: ReadonlyArray<IVisualItem>): Array<ITreeNode<IVisualItem>> {
  return ITEM_CATEGORIES.map(({ category, label }: ItemCategoryEntry): ITreeNode<IVisualItem> => ({
    children: items
      .filter((item: IVisualItem) => item.category === category)
      .map((item: IVisualItem) => ({ id: item.section, label: item.section, payload: item })),
    // No section is named with a colon, which an LTX header reads as its parents'.
    id: `category:${category}`,
    label,
  })).filter((node: ITreeNode<IVisualItem>) => node.children?.length);
}
