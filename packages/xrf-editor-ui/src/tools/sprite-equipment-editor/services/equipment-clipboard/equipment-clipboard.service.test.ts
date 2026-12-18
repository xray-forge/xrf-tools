import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import {
  EEquipmentPictureSource,
  SpriteEquipmentCopyRequest,
  SpriteEquipmentPasteRequest,
  SpriteEquipmentSaveRequest,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";

import { mockEquipmentSpriteMetadata, mockRect } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import {
  BREAD,
  dragSlot,
  FOLLOWS,
  IMockEquipmentServices,
  listRequests,
  mockEquipmentServices,
  VISUAL,
} from "@/tools/sprite-equipment-editor/fixtures/document.mocks";
import { mockItemCommands } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";

/** The tool's services, the bread's cell selected, with a clipboard holding a picture of `side` pixels. */
function mockClipboard(side: number = 64): IMockEquipmentServices {
  const services: IMockEquipmentServices = mockEquipmentServices();

  mockIpcCommands({
    ...mockItemCommands(services.configs, VISUAL, FOLLOWS),
    [ESpriteEquipmentCommand.CLOSE_PICTURES]: undefined,
    [ESpriteEquipmentCommand.COPY_PICTURE]: null,
    [ESpriteEquipmentCommand.PASTE_PICTURE]: { height: side, width: side },
    [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(mockEquipmentSpriteMetadata()),
  });
  mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_PASTED_PICTURE]: new Uint8Array([0x89, 0x50]) });
  services.grid.selectCell([BREAD.cells.y, BREAD.cells.x]);

  return services;
}

async function pasteOverBread({ clipboard, document }: IMockEquipmentServices): Promise<string> {
  clipboard.paste();
  await waitFor(() => expect(document.pastes.get("bread")).not.toBeNull());

  return listRequests<SpriteEquipmentPasteRequest>(ESpriteEquipmentCommand.PASTE_PICTURE)[0].sessionId;
}

describe("EquipmentClipboardService", () => {
  beforeEach(() => {
    resetMockInvoke();
    mockImageLoading();
  });

  it("pastes over the selected slot as a step its items carry, and copies what the slot shows", async () => {
    const services: IMockEquipmentServices = mockClipboard();
    const { clipboard, document, grid, picture } = services;

    expect(clipboard.source).toEqual({ cells: BREAD.cells, kind: EEquipmentPictureSource.SHEET, sheetId: "sheet" });
    expect(clipboard.target).toEqual({ height: 50, sections: ["bread"], width: 50 });

    const pictureId: string = await pasteOverBread(services);

    expect(listRequests<SpriteEquipmentPasteRequest>(ESpriteEquipmentCommand.PASTE_PICTURE)).toEqual([
      { height: 50, sessionId: pictureId, width: 50 },
    ]);
    expect(document.document.history.undoLabel).toBe("Paste a picture over the slot of bread");
    expect(clipboard.source).toEqual({ kind: EEquipmentPictureSource.PASTED, pictureId });

    await clipboard.copy();
    expect(listRequests<SpriteEquipmentCopyRequest>(ESpriteEquipmentCommand.COPY_PICTURE)).toEqual([
      { source: { kind: EEquipmentPictureSource.PASTED, pictureId } },
    ]);

    dragSlot(grid, [0, 6], [1, 9]);
    expect(picture.listLayers(document.sprites).map(({ cells }) => cells)).toEqual([mockRect({ x: 9, y: 1 })]);

    document.document.history.undo();
    document.document.history.undo();
    expect(document.pastes.get("bread")).toBeNull();
    expect(picture.listLayers(document.sprites)).toEqual([]);
  });

  it("saves the pictures pasted over the sheet once a person confirms writing over it", async () => {
    const services: IMockEquipmentServices = mockClipboard();
    const { save } = services;
    const pictureId: string = await pasteOverBread(services);
    const saved: Promise<boolean> = save.save();

    await waitFor(() => expect(save.confirmation).toMatchObject({ moved: 0, pasted: 1 }));
    save.answer(true);
    expect(await saved).toBe(true);
    expect(listRequests<SpriteEquipmentSaveRequest>(ESpriteEquipmentCommand.SAVE_ITEMS)[0].pastes).toEqual([
      { pictureId, section: "bread" },
    ]);
  });
});
