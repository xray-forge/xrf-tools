import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { isComputedProp } from "@wirestate/mobx";
import { resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteOpen } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import {
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
  mockRect,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import {
  BREAD,
  countReads,
  dragSlot,
  getYaw,
  mockEquipmentServices,
  OLD_BREAD,
  readItems,
  RIFLE,
  turnItem,
} from "@/tools/sprite-equipment-editor/fixtures/document.mocks";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EEquipmentPanelId } from "@/tools/sprite-equipment-editor/lib/panels/equipment-panel-id";

import { IEquipmentSource } from "./equipment-document.service";

describe("EquipmentDocumentService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("applies its mobx annotations", () => {
    const { document } = mockEquipmentServices();

    expect(isComputedProp(document, "looks")).toBe(true);
    expect(isComputedProp(document, "canEdit")).toBe(true);
  });

  it("reads an item as it is looked at, and only once", async () => {
    const { document } = mockEquipmentServices();

    await readItems(document, "wpn_ak74", "bread", "wpn_ak74");

    expect(countReads()).toBe(2);
    expect([...document.looks.keys()]).toEqual(["wpn_ak74", "bread"]);
  });

  it("draws an item as its own change, else as the first changed one it follows, else as its configs say", async () => {
    const { document } = mockEquipmentServices();

    await readItems(document, "bread", "bread_old", "bread_new", "wpn_ak74");

    const configured: Nullable<number> = getYaw(document, "wpn_ak74");

    turnItem(document, "bread", 40);
    turnItem(document, "bread_new", 10);

    expect(["bread", "bread_old", "bread_new", "wpn_ak74"].map((it: string) => getYaw(document, it))).toEqual([
      40,
      40,
      10,
      configured,
    ]);
  });

  it("tells the view what an undo changes, which picks the item and opens the panel showing it", async () => {
    const { commandBus, document, grid } = mockEquipmentServices();
    const opened: Array<unknown> = [];

    commandBus.register(PANEL_SET_ACTIVE_COMMAND, (command: unknown) => void opened.push(command));
    await readItems(document, "bread");
    turnItem(document, "bread", 40);
    grid.revealSprite(RIFLE);

    document.document.history.undo();

    expect(grid.selectedSprite?.section).toBe("bread");
    expect(opened).toEqual([{ panelId: EEquipmentPanelId.ICON, side: "right" }]);
  });

  it("keeps what is changed as the sheet is read again, reading its items again, and forgets it for another", async () => {
    const { document, editor } = mockEquipmentServices();

    await readItems(document, "bread");
    turnItem(document, "bread", 40);

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD] }), "read-again");
    await waitFor(() => expect(document.document.source?.sheet.sessionId).toBe("read-again"));
    expect(getYaw(document, "bread")).toBe(40);
    expect(document.document.unsavedCount).toBe(1);

    const open: EquipmentSpriteOpen = mockEquipmentSpriteOpen({ isDltx: true });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ open, sprites: [BREAD] }), "another");
    expect(document.document.unsavedCount).toBe(0);
    expect(document.document.history.undoLabel).toBeNull();
  });

  it("drops the steps over an item changed outside, keeping its edit as the files' word changes under it", async () => {
    const { configs, document, editor } = mockEquipmentServices();

    await readItems(document, "bread");
    turnItem(document, "bread", 40);
    configs.set("bread", {
      ...(document.document.source?.items.get("bread")?.configured as IconRenderConfig),
      visual: "x",
    });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD] }), "committed-elsewhere");
    await waitFor(() => expect(document.document.source?.items.get("bread")?.configured.visual).toBe("x"));

    expect(getYaw(document, "bread")).toBe(40);
    expect(document.document.history.undoLabel).toBeNull();
  });

  it("moves a slot with every item of it as one step", async () => {
    const { document, editor, grid } = mockEquipmentServices();
    const shared: EquipmentSprite = { ...OLD_BREAD, cells: BREAD.cells };

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [RIFLE, BREAD, shared] }), "sheet");
    await waitFor(() => expect(document.places.get("bread_old")).toEqual(BREAD.cells));

    expect(dragSlot(grid, [0, 6], [1, 9])).toBeNull();
    expect(document.moves).toEqual([
      { from: BREAD.cells, sections: ["bread", "bread_old"], to: mockRect({ x: 9, y: 1 }) },
    ]);
    expect(document.listSavedEdits(document.document.source as IEquipmentSource).places).toEqual([
      { place: mockRect({ x: 9, y: 1 }), read: BREAD.cells, section: "bread" },
      { place: mockRect({ x: 9, y: 1 }), read: BREAD.cells, section: "bread_old" },
    ]);
    expect(document.document.history.undoLabel).toBe("Move bread, bread_old");
    expect(grid.selectedCell).toEqual([1, 9]);
  });

  it("lets the item picked leave a shared slot alone with Alt held, or for the nearest free cells", async () => {
    const { document, editor, grid, slot } = mockEquipmentServices();
    const shared: EquipmentSprite = { ...OLD_BREAD, cells: BREAD.cells };

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [RIFLE, BREAD, shared] }), "sheet");
    await waitFor(() => expect(document.places.get("bread_old")).toEqual(BREAD.cells));

    grid.revealSprite(shared);

    expect(slot.ownPlace).toEqual(mockRect({ x: 5 }));
    expect(dragSlot(grid, [0, 6], [1, 9], true)).toBeNull();
    expect(document.moves).toEqual([{ from: BREAD.cells, sections: ["bread_old"], to: mockRect({ x: 9, y: 1 }) }]);
    expect(document.document.history.undoLabel).toBe("Move bread_old");
    expect(slot.ownPlace).toBeNull();

    document.document.history.undo();
    grid.revealSprite(BREAD);
    slot.giveOwnSlot();

    expect(document.places.get("bread")).toEqual(mockRect({ x: 5 }));
    expect(document.places.get("bread_old")).toEqual(BREAD.cells);
    expect(document.document.history.undoLabel).toBe("Give bread its own slot");
  });

  it("refuses to drop a slot over another or off the sheet, making no step", () => {
    const { document, grid } = mockEquipmentServices();

    expect(dragSlot(grid, [0, 0], [0, 4])).toBe("It would lie over bread");
    expect(dragSlot(grid, [0, 7], [0, 20])).toBe("It would lie off the sheet");
    expect(document.document.history.undoLabel).toBeNull();
    expect(document.moves).toEqual([]);
  });

  it("grows and shrinks the sheet's grid from its top left as steps, never off a cell an item lies in", () => {
    const { document, editor, grid } = mockEquipmentServices();
    const side: number = 20 * editor.cellSize;

    expect(grid.ownSize).toEqual({ columns: 20, rows: 20 });
    expect(dragSlot(grid, [0, 7], [0, 21])).toBe("It would lie off the sheet");

    grid.resize({ columns: 22, rows: 20 });

    expect(document.edits.size).toEqual({ columns: 22, rows: 20 });
    expect(grid.sheetPixels).toEqual({ height: side, width: 22 * editor.cellSize });
    expect(dragSlot(grid, [0, 7], [0, 21])).toBeNull();
    expect(grid.findResizeRefusal({ columns: 21, rows: 20 })).toBe("bread_old lies in the cells it would lose");

    grid.resize({ columns: 21, rows: 20 });
    expect(document.edits.size).toEqual({ columns: 22, rows: 20 });

    document.document.history.undo();
    document.document.history.undo();
    expect(document.edits.size).toBeNull();

    grid.resize({ columns: 19, rows: 20 });
    grid.resize({ columns: 20, rows: 20 });
    expect(document.edits.size).toBeNull();
    expect(document.document.history.undoLabel).toBe("Resize the sheet to 20 x 20 cells");
  });
});
