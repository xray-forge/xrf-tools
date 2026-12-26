import { describe, expect, it } from "@jest/globals";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentSprite, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { IEquipmentLayout, toEquipmentLayout } from "@/core/sprite-equipment/lib";

function mockLayout(sprites: Array<EquipmentSprite>): IEquipmentLayout {
  return toEquipmentLayout(1000, 500, 50, sprites);
}

function getSectionsAt(layout: IEquipmentLayout, row: number, column: number): Array<string> {
  return layout.at([row, column]).map((it: EquipmentSprite) => it.section);
}

describe("toEquipmentLayout", () => {
  it("covers every cell a rectangle spans", () => {
    const layout: IEquipmentLayout = mockLayout([
      mockEquipmentSprite("wpn_ak74", { cells: mockRect({ x: 2, y: 1, width: 3, height: 2 }) }),
    ]);

    expect(getSectionsAt(layout, 1, 2)).toEqual(["wpn_ak74"]);
    expect(getSectionsAt(layout, 2, 4)).toEqual(["wpn_ak74"]);
    expect(getSectionsAt(layout, 1, 5)).toEqual([]);
    expect(getSectionsAt(layout, 3, 2)).toEqual([]);
  });

  it("keeps every section sharing a slot, in declaration order", () => {
    // Variants such as `_nimble` and `_snag` inherit their base weapon's position, so several sections share one slot.
    const slot = { cells: mockRect({ x: 2, y: 1, width: 2, height: 2 }) };
    const layout: IEquipmentLayout = mockLayout([
      mockEquipmentSprite("wpn_ak74", slot),
      mockEquipmentSprite("wpn_ak74_nimble", slot),
      mockEquipmentSprite("wpn_ak74_snag", slot),
    ]);

    expect(getSectionsAt(layout, 1, 2)).toEqual(["wpn_ak74", "wpn_ak74_nimble", "wpn_ak74_snag"]);
  });

  it("answers the same empty array for every unclaimed cell", () => {
    const layout: IEquipmentLayout = mockLayout([mockEquipmentSprite("wpn_ak74")]);

    expect(layout.at([9, 9])).toBe(layout.at([8, 8]));
  });

  it("keeps rectangles that leave the sheet rather than discarding them", () => {
    const layout: IEquipmentLayout = mockLayout([
      mockEquipmentSprite("inside"),
      mockEquipmentSprite("over_the_right_edge", { cells: mockRect({ x: 19, width: 3 }) }),
      mockEquipmentSprite("below_the_bottom_edge", { cells: mockRect({ y: 9, height: 3 }) }),
    ]);

    expect(layout.outside.map((it: EquipmentSprite) => it.section)).toEqual([
      "over_the_right_edge",
      "below_the_bottom_edge",
    ]);
    // The part on the sheet still answers with the section.
    expect(getSectionsAt(layout, 0, 19)).toEqual(["over_the_right_edge"]);
    expect(getSectionsAt(layout, 0, 21)).toEqual(["over_the_right_edge"]);
  });

  it("builds a lattice that spans every rectangle it indexes", () => {
    // On a lattice narrower than its sprites, one cell would answer with another's sections.
    const layout: IEquipmentLayout = mockLayout([
      mockEquipmentSprite("wide", { cells: mockRect({ x: 25 }) }),
      mockEquipmentSprite("second_row", { cells: mockRect({ x: 5, y: 1 }) }),
    ]);

    expect(layout.grid.columns).toBe(26);
    expect(getSectionsAt(layout, 0, 25)).toEqual(["wide"]);
    expect(getSectionsAt(layout, 1, 5)).toEqual(["second_row"]);
  });
});
