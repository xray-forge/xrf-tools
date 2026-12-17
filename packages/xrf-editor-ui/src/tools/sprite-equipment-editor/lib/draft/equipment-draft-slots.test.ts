import { describe, expect, it } from "@jest/globals";
import { EquipmentSheetPicture, SheetSlotContent } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentSheetPicture, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import {
  describeEquipmentDraftSlot,
  EEquipmentDraftStatus,
  findEquipmentDraftSlot,
  IEquipmentDraftSlot,
  toEquipmentDraftSlots,
  toEquipmentDraftTree,
} from "./equipment-draft-slots";

function mockSlot(content: SheetSlotContent, sections: Array<string> = ["wpn_ak74", "wpn_pm"]): IEquipmentDraftSlot {
  return toEquipmentDraftSlots([mockEquipmentSheetPicture(sections[0], { content, sections })])[0];
}

const DRAWN: SheetSlotContent = { kind: "shown", section: "wpn_pm", source: "model", unlike: [] };
const MIXED: SheetSlotContent = { kind: "shown", section: "wpn_pm", source: "file", unlike: ["wpn_ak74"] };
const FAILED: SheetSlotContent = {
  isBlank: false,
  kind: "kept",
  reason: { error: "No such model.", kind: "failed", section: "wpn_pm" },
};
const DISPUTED: SheetSlotContent = { isBlank: false, kind: "kept", reason: { kind: "disputed" } };
const UNPICTURED: SheetSlotContent = { isBlank: true, kind: "kept", reason: { kind: "unpictured" } };

describe("toEquipmentDraftSlots", () => {
  it("names a slot by the item it shows or failed to, and by its first where it shows none", () => {
    expect([DRAWN, FAILED, DISPUTED].map((content) => mockSlot(content).section)).toEqual([
      "wpn_pm",
      "wpn_pm",
      "wpn_ak74",
    ]);
  });

  it("tells a slot shared by unlike items from one that shows all it holds", () => {
    expect([DRAWN, MIXED, FAILED, DISPUTED, UNPICTURED].map((content) => mockSlot(content).status)).toEqual([
      EEquipmentDraftStatus.MODEL,
      EEquipmentDraftStatus.MIXED,
      EEquipmentDraftStatus.FAILED,
      EEquipmentDraftStatus.DISPUTED,
      EEquipmentDraftStatus.UNPICTURED,
    ]);
  });
});

describe("toEquipmentDraftTree", () => {
  it("lists what is worth a look first, and no group without a slot", () => {
    const pictures: Array<EquipmentSheetPicture> = [
      mockEquipmentSheetPicture("wpn_pm"),
      mockEquipmentSheetPicture("wpn_ak74", { cells: mockRect({ x: 3 }), content: FAILED }),
    ];

    expect(toEquipmentDraftTree(toEquipmentDraftSlots(pictures)).map(({ label }) => label)).toEqual([
      "Failed",
      "Drawn from models",
    ]);
  });
});

describe("findEquipmentDraftSlot", () => {
  it("finds a slot by any of its cells and by none beside it", () => {
    const slots: Array<IEquipmentDraftSlot> = toEquipmentDraftSlots([
      mockEquipmentSheetPicture("wpn_ak74", { cells: mockRect({ height: 2, width: 3, x: 2, y: 1 }) }),
    ]);

    expect(findEquipmentDraftSlot(slots, [2, 4])).toBe(slots[0]);
    expect(findEquipmentDraftSlot(slots, [2, 5])).toBeNull();
    expect(findEquipmentDraftSlot(slots, [0, 2])).toBeNull();
  });
});

describe("describeEquipmentDraftSlot", () => {
  it("gives the reason a slot kept what it had, and whether that is nothing", () => {
    expect(describeEquipmentDraftSlot(mockSlot(FAILED))).toBe(
      "wpn_pm could not be drawn, so it keeps the old picture. No such model."
    );
    expect(describeEquipmentDraftSlot(mockSlot(UNPICTURED))).toContain("so it stays empty.");
  });

  it("names the items a shared picture does not look like", () => {
    expect(describeEquipmentDraftSlot(mockSlot(MIXED))).toContain("Items of another look use it too: wpn_ak74.");
  });
});
