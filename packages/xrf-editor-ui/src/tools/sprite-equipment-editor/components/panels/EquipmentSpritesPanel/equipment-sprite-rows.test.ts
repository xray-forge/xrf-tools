import { describe, expect, it } from "@jest/globals";

import { mockEquipmentSprite, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { toEquipmentLayout } from "@/core/sprite-equipment/lib";

import { IEquipmentSpriteRow, toEquipmentSpriteRows } from "./equipment-sprite-rows";

const LAYOUT = toEquipmentLayout(1000, 500, 50, [
  mockEquipmentSprite("wpn_ak74", { cells: mockRect({ x: 2, y: 1 }), origin: "items\\weapons\\w_ak74.ltx" }),
  mockEquipmentSprite("wpn_pm", { cells: mockRect({ x: 4, y: 0 }), origin: "items\\weapons\\w_pm.ltx" }),
  mockEquipmentSprite("af_medusa", { cells: mockRect({ x: 6, y: 2 }), origin: "items\\artefacts.ltx" }),
]);

function getSections(rows: Array<IEquipmentSpriteRow>): Array<string> {
  return rows.map((row: IEquipmentSpriteRow) => row.sprite.section);
}

describe("toEquipmentSpriteRows", () => {
  it("lists everything in declaration order when nothing is typed", () => {
    expect(getSections(toEquipmentSpriteRows(LAYOUT, ""))).toEqual(["wpn_ak74", "wpn_pm", "af_medusa"]);
  });

  it("reveals a row at the top left of its rectangle", () => {
    // Row first, the way the lattice is indexed, while the sprite carries x before y.
    expect(toEquipmentSpriteRows(LAYOUT, "wpn_ak74")[0].cell).toEqual([1, 2]);
  });

  it("matches a section by name, ignoring case", () => {
    expect(getSections(toEquipmentSpriteRows(LAYOUT, "AK74"))).toEqual(["wpn_ak74"]);
  });

  it("matches everything one config declared", () => {
    // Finding a file's whole contribution is the other question this list answers, and a section name cannot ask it.
    expect(getSections(toEquipmentSpriteRows(LAYOUT, "artefacts.ltx"))).toEqual(["af_medusa"]);
  });

  it("answers nothing while no sheet is open", () => {
    expect(toEquipmentSpriteRows(null, "")).toEqual([]);
  });
});
