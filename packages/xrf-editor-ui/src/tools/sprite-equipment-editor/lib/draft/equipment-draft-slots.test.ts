import { describe, expect, it } from "@jest/globals";
import { EquipmentDraftEntry } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { SheetSlotContent } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentDraftEntry, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";

import {
  describeEquipmentDraftSlot,
  EEquipmentDraftStatus,
  findEquipmentDraftSlot,
  IEquipmentDraftSlot,
  toEquipmentDraftSlots,
  toEquipmentDraftTree,
} from "./equipment-draft-slots";

function mockSlot(content: SheetSlotContent, sections: Array<string> = ["wpn_ak74", "wpn_pm"]): IEquipmentDraftSlot {
  return toEquipmentDraftSlots([mockEquipmentDraftEntry(sections[0], { content, sections })])[0];
}

const DRAWN: SheetSlotContent = { isPicked: false, kind: "shown", section: "wpn_pm", source: "model", unlike: [] };
const MIXED: SheetSlotContent = {
  isPicked: false,
  kind: "shown",
  section: "wpn_pm",
  source: "file",
  unlike: ["wpn_ak74"],
};
const PICKED: SheetSlotContent = { ...MIXED, isPicked: true };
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

  it("tells a slot shared by unlike items from one that shows all it holds, or the item picked", () => {
    expect([DRAWN, MIXED, PICKED, FAILED, DISPUTED, UNPICTURED].map((content) => mockSlot(content).status)).toEqual([
      EEquipmentDraftStatus.MODEL,
      EEquipmentDraftStatus.MIXED,
      EEquipmentDraftStatus.PICKED,
      EEquipmentDraftStatus.FAILED,
      EEquipmentDraftStatus.DISPUTED,
      EEquipmentDraftStatus.UNPICTURED,
    ]);
  });
});

describe("toEquipmentDraftTree", () => {
  it("lists what is worth a look first, and no group without a slot", () => {
    const entries: Array<EquipmentDraftEntry> = [
      mockEquipmentDraftEntry("wpn_pm"),
      mockEquipmentDraftEntry("wpn_ak74", { cells: mockRect({ x: 3 }), content: FAILED }),
    ];

    expect(toEquipmentDraftTree(toEquipmentDraftSlots(entries)).map(({ label }) => label)).toEqual([
      "Failed",
      "Drawn from models",
    ]);
  });
});

describe("findEquipmentDraftSlot", () => {
  it("finds a slot by any of its cells and by none beside it", () => {
    const slots: Array<IEquipmentDraftSlot> = toEquipmentDraftSlots([
      mockEquipmentDraftEntry("wpn_ak74", { cells: mockRect({ height: 2, width: 3, x: 2, y: 1 }) }),
    ]);

    expect(findEquipmentDraftSlot(slots, [2, 4])).toBe(slots[0]);
    expect(findEquipmentDraftSlot(slots, [2, 5])).toBeNull();
    expect(findEquipmentDraftSlot(slots, [0, 2])).toBeNull();
  });

  it("finds the one seen where slots lie over each other", () => {
    const slots: Array<IEquipmentDraftSlot> = toEquipmentDraftSlots([
      mockEquipmentDraftEntry("wpn_ak74"),
      mockEquipmentDraftEntry("wpn_pm"),
    ]);

    expect(findEquipmentDraftSlot(slots, [0, 0])).toBe(slots[1]);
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

  it("says a person picked the item shown", () => {
    expect(describeEquipmentDraftSlot(mockSlot(PICKED))).toBe(
      "Shows the icon file wpn_pm names. Picked among the items sharing it. Items of another look use it too: wpn_ak74."
    );
  });
});
