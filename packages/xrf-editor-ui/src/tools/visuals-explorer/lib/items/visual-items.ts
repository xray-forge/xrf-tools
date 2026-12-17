import { EQUIPMENT_ITEM_KINDS, EquipmentItemKindEntry, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { XrayAsset, XrayLogicalPath } from "@xrf/ipc/types/xrf-vfs";
import { ITreeNode } from "@xrf/ui/tree";

/** An item of the configs: its place on the inventory sheet, and the model it lies in the world as. */
export interface IVisualItem {
  sprite: EquipmentSprite;
  visual: XrayLogicalPath;
  /** Whether the browsed roots hold that model. */
  isModelFound: boolean;
}

/**
 * @param sprites - Every section placed on the inventory sheet.
 * @param visuals - Every model of the browsed roots.
 * @returns Those naming a model, by section name.
 */
export function listVisualItems(
  sprites: ReadonlyArray<EquipmentSprite>,
  visuals: ReadonlyArray<XrayAsset>
): Array<IVisualItem> {
  const held: ReadonlySet<string> = new Set(visuals.map((asset: XrayAsset) => asset.logicalPath));

  return sprites
    .flatMap((sprite: EquipmentSprite): Array<IVisualItem> =>
      sprite.visual ? [{ isModelFound: held.has(sprite.visual), sprite, visual: sprite.visual }] : []
    )
    .sort((left: IVisualItem, right: IVisualItem) => left.sprite.section.localeCompare(right.sprite.section));
}

/**
 * @param items - Items in the order each kind lists them.
 * @returns A row for each kind there are items of, holding theirs, each named by its section.
 */
export function toVisualItemTree(items: ReadonlyArray<IVisualItem>): Array<ITreeNode<IVisualItem>> {
  return EQUIPMENT_ITEM_KINDS.map(({ kind, label }: EquipmentItemKindEntry): ITreeNode<IVisualItem> => ({
    children: items
      .filter((item: IVisualItem) => item.sprite.kind === kind)
      .map((item: IVisualItem) => ({ id: item.sprite.section, label: item.sprite.section, payload: item })),
    // No section is named with a colon, which an LTX header reads as its parents'.
    id: `kind:${kind}`,
    label,
  })).filter((node: ITreeNode<IVisualItem>) => node.children?.length);
}
