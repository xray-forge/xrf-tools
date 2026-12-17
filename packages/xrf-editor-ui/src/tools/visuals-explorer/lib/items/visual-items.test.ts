import { describe, expect, it } from "@jest/globals";
import { EEquipmentItemKind } from "@xrf/ipc/types/xrf-sprite";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { ITreeNode } from "@xrf/ui/tree";

import { mockEquipmentSprite } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import { IVisualItem, listVisualItems, toVisualItemTree } from "./visual-items";

const AK74: string = "meshes\\wpn\\wpn_ak74.ogf";

const VISUALS: Array<XrayAsset> = [
  { container: { kind: "directory", relativePath: AK74, root: "C:\\gamedata" }, logicalPath: AK74 },
];

describe("listVisualItems", () => {
  it("lists the sections naming a model by name, marking a model the roots do not hold", () => {
    const items: Array<IVisualItem> = listVisualItems(
      [
        mockEquipmentSprite("wpn_pm", { visual: "meshes\\wpn\\wpn_pm.ogf" }),
        mockEquipmentSprite("wpn_ak74", { visual: AK74 }),
        mockEquipmentSprite("sheet_only"),
      ],
      VISUALS
    );

    expect(items.map((it: IVisualItem) => [it.sprite.section, it.isModelFound])).toEqual([
      ["wpn_ak74", true],
      ["wpn_pm", false],
    ]);
  });
});

describe("toVisualItemTree", () => {
  it("groups items by kind, leaving out the kinds there are none of", () => {
    const items: Array<IVisualItem> = listVisualItems(
      [
        mockEquipmentSprite("medkit", { kind: EEquipmentItemKind.CONSUMABLE, visual: "meshes\\medkit.ogf" }),
        mockEquipmentSprite("wpn_ak74", { kind: EEquipmentItemKind.WEAPON, visual: AK74 }),
        mockEquipmentSprite("wpn_ak74u", { kind: EEquipmentItemKind.WEAPON, visual: AK74 }),
      ],
      VISUALS
    );

    expect(
      toVisualItemTree(items).map((group: ITreeNode<IVisualItem>) => [
        group.label,
        group.children?.map((node: ITreeNode<IVisualItem>) => node.label),
      ])
    ).toEqual([
      ["Weapons", ["wpn_ak74", "wpn_ak74u"]],
      ["Food and medicine", ["medkit"]],
    ]);
  });
});
