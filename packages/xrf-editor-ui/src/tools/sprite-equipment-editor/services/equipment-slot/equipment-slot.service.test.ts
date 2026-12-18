import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { mockEquipmentSpriteMetadata } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import {
  BREAD,
  dragSlot,
  mockEquipmentServices,
  OLD_BREAD,
  RIFLE,
} from "@/tools/sprite-equipment-editor/fixtures/document.mocks";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";

describe("EquipmentSlotService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("picks the item a shared slot shows as a step each, one a slot, and keeps it on the item as it moves", async () => {
    const { document, editor, grid, slot } = mockEquipmentServices();
    const shared: EquipmentSprite = { ...OLD_BREAD, cells: BREAD.cells };

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [RIFLE, BREAD, shared] }), "sheet");
    await waitFor(() => expect(document.places.get("bread_old")).toEqual(BREAD.cells));

    grid.revealSprite(shared);

    expect(slot.items.map((it: EquipmentSprite) => it.section)).toEqual(["bread", "bread_old"]);
    expect(slot.picked).toBeNull();

    slot.pick("bread_old");
    expect(slot.picked).toBe("bread_old");
    expect(document.document.history.undoLabel).toBe("Show bread_old in its slot");

    slot.pick("bread");
    expect(document.edits.picks).toEqual(["bread"]);

    expect(dragSlot(grid, [0, 6], [1, 9])).toBeNull();
    expect(document.edits.picks).toEqual(["bread"]);
    expect(slot.picked).toBe("bread");

    slot.pick(null);
    expect(document.edits.picks).toEqual([]);
    expect(document.document.history.undoLabel).toBe("Let the slot of bread choose what it shows");

    grid.revealSprite(RIFLE);
    expect(slot.items).toEqual([]);
  });
});
