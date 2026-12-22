import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { save } from "@tauri-apps/plugin-dialog";
import { waitFor } from "@testing-library/react";
import { isComputedProp } from "@wirestate/mobx";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { SpriteEquipmentSaveAsRequest, SpriteEquipmentSaveRequest } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import {
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
  mockRect,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import {
  BREAD,
  countReads,
  dragSlot,
  FOLLOWS,
  getYaw,
  listRequests,
  mockEquipmentServices,
  OLD_BREAD,
  readItems,
  RIFLE,
  turnItem,
  VISUAL,
} from "@/tools/sprite-equipment-editor/fixtures/document.mocks";
import { mockItemCommands, mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";

function listSaves(): Array<Array<ItemRenderChange>> {
  return listRequests<SpriteEquipmentSaveRequest>(ESpriteEquipmentCommand.SAVE_ITEMS).map(({ renders }) => renders);
}

describe("EquipmentSaveService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("applies its mobx annotations", () => {
    const { save: service } = mockEquipmentServices();

    expect(isComputedProp(service, "isSheetReady")).toBe(true);
    expect(isComputedProp(service, "canSaveAs")).toBe(true);
  });

  it("saves every changed item at once, answered as the files then say, and undoes past the save", async () => {
    const { configs, document, save: service } = mockEquipmentServices();

    await readItems(document, "wpn_ak74", "bread", "bread_old");
    turnItem(document, "wpn_ak74", 30);
    turnItem(document, "bread", 40);

    const reads: number = countReads();

    expect(await service.save()).toBe(true);
    expect(countReads()).toBe(reads);
    expect(listSaves()).toEqual([
      [
        expect.objectContaining({ read: expect.objectContaining({ visual: null }), section: "wpn_ak74" }),
        expect.objectContaining({ section: "bread" }),
      ],
    ]);
    expect(configs.get("bread")?.view.yaw).toBe(40);
    expect(document.document.source?.items.get("bread_old")?.configured.view.yaw).toBe(40);
    expect(service.published.unsavedCount).toBe(0);

    service.published.history.undo();
    expect(getYaw(document, "bread")).not.toBe(40);
    expect(service.published.unsavedCount).toBe(1);
    expect(service.published.history.undoLabel).toBe("Change yaw of wpn_ak74");
  });

  it("keeps what is changed where saving it is refused", async () => {
    const { document, save: service } = mockEquipmentServices();

    await readItems(document, "bread");
    turnItem(document, "bread", 40);
    mockIpcCommands({
      [ESpriteEquipmentCommand.SAVE_ITEMS]: () => {
        throw new Error("the file is archived");
      },
    });

    expect(await service.save()).toBe(false);
    expect(service.saving.error?.message).toContain("archived");
    expect(getYaw(document, "bread")).toBe(40);
  });

  it("offers to save while the items of a sheet read again fail to read, the save answering them", async () => {
    const { configs, document, editor, save: service } = mockEquipmentServices();

    await readItems(document, "bread", "bread_old");
    turnItem(document, "bread", 40);
    mockIpcCommands({
      ...mockItemCommands(configs, VISUAL, FOLLOWS),
      [ESpriteEquipmentCommand.READ_ITEMS]: () => {
        throw new Error("the configs do not resolve");
      },
    });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD, OLD_BREAD] }), "read-again");
    await waitFor(() => expect(document.reading.error?.message).toContain("do not resolve"));

    expect(service.published.canSave).toBe(true);
    expect(await service.save()).toBe(true);
    expect(document.document.source?.sheet.sessionId).toBe("read-again");
    expect(document.document.source?.items.get("bread_old")?.configured.view.yaw).toBe(40);
    expect(document.reading.isLoading).toBe(false);
  });

  it("offers to save nothing of configs patched by DLTX files", async () => {
    const { document, save: service } = mockEquipmentServices(mockEquipmentSpriteOpen({ isDltx: true }));

    await readItems(document, "bread");
    turnItem(document, "bread", 40);

    expect(service.published.canSave).toBe(false);
    expect(listSaves()).toHaveLength(0);
  });

  it("writes slots moved over the sheet only once that is confirmed, and reads the sheet again after", async () => {
    const { configs, document, editor, grid, save: service } = mockEquipmentServices();
    const shared: EquipmentSprite = { ...OLD_BREAD, cells: BREAD.cells };

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [RIFLE, BREAD, shared] }), "sheet");
    mockIpcCommands({
      ...mockItemCommands(configs, VISUAL, FOLLOWS),
      [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(mockEquipmentSpriteMetadata()),
    });
    await waitFor(() => expect(document.places.get("bread_old")).toEqual(BREAD.cells));
    dragSlot(grid, [0, 6], [1, 9]);

    const declined: Promise<boolean> = service.save();

    await waitFor(() => expect(service.confirmation).toMatchObject({ made: null, moved: 1 }));
    service.answer(false);
    expect(await declined).toBe(false);
    expect(listSaves()).toHaveLength(0);
    expect(service.published.unsavedCount).toBe(2);

    const confirmed: Promise<boolean> = service.save();

    await waitFor(() => expect(service.confirmation).not.toBeNull());
    service.answer(true);
    expect(await confirmed).toBe(true);
    expect(listRequests<SpriteEquipmentSaveRequest>(ESpriteEquipmentCommand.SAVE_ITEMS)[0].edits.places).toEqual([
      { place: mockRect({ x: 9, y: 1 }), read: BREAD.cells, section: "bread" },
      { place: mockRect({ x: 9, y: 1 }), read: BREAD.cells, section: "bread_old" },
    ]);
    expect(mockInvoke.mock.calls.some(([command]) => command === ESpriteEquipmentCommand.RELOAD_SPRITE)).toBe(true);
    expect(service.confirmation).toBeNull();
  });

  it("sizes the sheet back by an undo past the save that resized it", async () => {
    const { configs, document, grid, save: service } = mockEquipmentServices();

    mockIpcCommands({
      ...mockItemCommands(configs, VISUAL, FOLLOWS),
      [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(
        mockEquipmentSpriteMetadata({ size: { columns: 22, rows: 20 }, sprites: [RIFLE, BREAD, OLD_BREAD] })
      ),
    });
    grid.resize({ columns: 22, rows: 20 });

    const saved: Promise<boolean> = service.save();

    await waitFor(() => expect(service.confirmation).not.toBeNull());
    service.answer(true);
    expect(await saved).toBe(true);
    expect(document.edits.size).toBeNull();

    document.document.history.undo();
    expect(document.edits.size).toEqual({ columns: 20, rows: 20 });
    expect(service.published.unsavedCount).toBe(1);

    document.document.history.redo();
    expect(document.edits.size).toBeNull();
  });

  it("writes the sheet as shown to a file of its own, leaving the document as it is", async () => {
    const { grid, save: service } = mockEquipmentServices();

    mockIpcCommands({ ...mockItemCommands(new Map()), [ESpriteEquipmentCommand.SAVE_SHEET_AS]: null });
    jest.mocked(save).mockResolvedValue("C:\\out\\sheet.png");
    dragSlot(grid, [0, 7], [0, 9]);
    await service.saveAs();

    expect(listRequests<SpriteEquipmentSaveAsRequest>(ESpriteEquipmentCommand.SAVE_SHEET_AS)).toEqual([
      {
        draftId: null,
        edits: {
          picks: [],
          places: [{ place: mockRect({ x: 9 }), read: OLD_BREAD.cells, section: "bread_old" }],
          size: null,
        },
        pastes: [],
        path: "C:\\out\\sheet.png",
        sheetId: "sheet",
      },
    ]);
    expect(service.confirmation).toBeNull();
    expect(service.published.unsavedCount).toBe(1);
  });

  it("tells a Save as over the open sheet is refused, and leaves the sheet and the document as they are", async () => {
    const { grid, save: service } = mockEquipmentServices();

    mockIpcCommands({
      ...mockItemCommands(new Map()),
      [ESpriteEquipmentCommand.SAVE_SHEET_AS]: () => {
        throw new Error(
          "'C:\\game\\ui_icon_equipment.dds' is read as the open sheet. Use Save to write over the open sheet"
        );
      },
    });
    jest.mocked(save).mockResolvedValue("C:\\game\\ui_icon_equipment.dds");
    dragSlot(grid, [0, 7], [0, 9]);
    await service.saveAs();

    expect(service.savingAs.error?.message).toContain("Use Save to write over the open sheet");
    expect(mockInvoke.mock.calls.some(([command]) => command === ESpriteEquipmentCommand.RELOAD_SPRITE)).toBe(false);
    expect(service.published.unsavedCount).toBe(1);
  });
});
