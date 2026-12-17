import { describe, expect, it } from "@jest/globals";
import { EItemCategory } from "@xrf/ipc/types/xrf-item";
import { XrayAsset } from "@xrf/ipc/types/xrf-vfs";
import { ITreeNode } from "@xrf/ui/tree";

import { mockItem } from "@/tools/visuals-explorer/fixtures/visual-items.mocks";

import { IVisualItem, listVisualItems, toVisualItemTree } from "./visual-items";

const AK74: string = "meshes\\wpn\\wpn_ak74.ogf";

const VISUALS: Array<XrayAsset> = [
  { container: { kind: "directory", relativePath: AK74, root: "C:\\gamedata" }, logicalPath: AK74 },
];

describe("listVisualItems", () => {
  it("lists the sections naming a model by name, marking a model the roots do not hold", () => {
    const items: ReadonlyArray<IVisualItem> = listVisualItems(
      [
        mockItem("wpn_pm", { visual: "meshes\\wpn\\wpn_pm.ogf" }),
        mockItem("wpn_ak74", { visual: AK74 }),
        mockItem("no_model"),
      ],
      VISUALS
    );

    expect(items.map((it: IVisualItem) => [it.section, it.isModelFound])).toEqual([
      ["wpn_ak74", true],
      ["wpn_pm", false],
    ]);
  });
});

describe("toVisualItemTree", () => {
  it("groups items by category, leaving out the categories there are none of", () => {
    const items: ReadonlyArray<IVisualItem> = listVisualItems(
      [
        mockItem("medkit", { category: EItemCategory.MEDICINE, visual: "meshes\\medkit.ogf" }),
        mockItem("wpn_ak74", { category: EItemCategory.RIFLES, visual: AK74 }),
        mockItem("wpn_ak74u", { category: EItemCategory.RIFLES, visual: AK74 }),
      ],
      VISUALS
    );

    expect(
      toVisualItemTree(items).map((group: ITreeNode<IVisualItem>) => [
        group.label,
        group.children?.map((node: ITreeNode<IVisualItem>) => node.label),
      ])
    ).toEqual([
      ["Medicine", ["medkit"]],
      ["Rifles", ["wpn_ak74", "wpn_ak74u"]],
    ]);
  });
});
