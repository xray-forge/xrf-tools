import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { save } from "@tauri-apps/plugin-dialog";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { flowResult, isComputedProp } from "@wirestate/mobx";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import {
  IpcCommandMocks,
  listMockBulkCalls,
  mockInvoke,
  mockIpcBulkRoutes,
  mockIpcCommands,
  resetMockBulk,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import {
  EquipmentDraftEntry,
  EquipmentSheetDraftMetadata,
  SpriteEquipmentComposeRequest,
  SpriteEquipmentRedrawRequest,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { JobsService } from "@/core/jobs/services/jobs.service";
import {
  mockEquipmentDraftEntry,
  mockEquipmentSheetDraft,
  mockEquipmentSpriteMetadata,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { noop } from "@/lib/callbacks/noop";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftService } from "./equipment-draft.service";

const SHEET_ID: string = "open-sheet";

function mockServices(): {
  editor: SpriteEquipmentEditorService;
  service: EquipmentDraftService;
  view: EquipmentSheetViewService;
} {
  mockIpcCommands({
    [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
    [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => ({
      draft: mockEquipmentSheetDraft(request.sheetId, {
        density: request.density,
        entries: [mockEquipmentDraftEntry("wpn_ak74")],
      }),
      outcome: EJobOutcome.COMPLETED,
      sessionId: request.sessionId,
    }),
    [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(mockEquipmentSpriteMetadata()),
    [ESpriteEquipmentCommand.SAVE_DRAFT]: null,
  });
  mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]) });
  mockImageLoading();

  const container: Container = mockContainer([
    JobsService,
    AssetService,
    SpriteEquipmentPackerService,
    SpriteEquipmentEditorService,
    EquipmentGridService,
    EquipmentDraftService,
    EquipmentSheetViewService,
  ]);
  const editor: SpriteEquipmentEditorService = container.get(SpriteEquipmentEditorService);

  mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata(), SHEET_ID);

  const service: EquipmentDraftService = container.get(EquipmentDraftService);

  service.onProvision();

  return { editor, service, view: container.get(EquipmentSheetViewService) };
}

/**
 * Answers each redraw with a sheet whose item has an image of its own.
 *
 * @param commands - What else is answered.
 * @returns What each redraw was asked for, filled as they are.
 */
function mockRedraws(commands: IpcCommandMocks = {}): Array<SpriteEquipmentRedrawRequest> {
  const asked: Array<SpriteEquipmentRedrawRequest> = [];

  mockIpcCommands({
    [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
    [ESpriteEquipmentCommand.REDRAW_DRAFT]: ({ request }: { request: SpriteEquipmentRedrawRequest }) => {
      asked.push(request);

      return mockEquipmentSheetDraft(SHEET_ID, {
        entries: [mockEquipmentDraftEntry("wpn_ak74", {}, `drawn-again-${asked.length}`)],
      });
    },
    [ESpriteEquipmentCommand.SAVE_DRAFT]: null,
    ...commands,
  });

  return asked;
}

function listCalls(asked: ESpriteEquipmentCommand): Array<unknown> {
  return mockInvoke.mock.calls.filter(([command]) => command === asked);
}

describe("EquipmentDraftService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockBulk();
  });

  it("applies its mobx annotations", () => {
    const { service, view } = mockServices();

    expect(isComputedProp(service, "draft")).toBe(true);
    expect(isComputedProp(view, "shown")).toBe(true);
  });

  it("makes a sheet as fine as the open one until another density is chosen", async () => {
    const { service } = mockServices();

    await service.make();
    expect(service.draft?.density).toBe(VANILLA_ICON_CELL_SIZE);

    service.setDensity(200);
    await service.make();
    expect(service.draft?.density).toBe(200);
  });

  it("shows the new sheet once it is decoded, and the open one while that is held", async () => {
    const { service, view } = mockServices();

    await service.make();
    await waitFor(() => expect(view.isDraftShown).toBe(true));
    expect(view.shown).toBe(service.picture.value);

    view.setCompared(true);
    expect(view.shown?.image).toBe(view.current?.image);

    view.setCompared(false);
    service.discard();
    expect(view.next).toBeNull();
    expect(view.shown?.image).toBe(view.current?.image);
  });

  it("reads only the image drawn again, and lets only the one it replaces go", async () => {
    const { service, view } = mockServices();
    const revoke = jest.spyOn(URL, "revokeObjectURL");

    await service.make();
    await waitFor(() => expect(view.next?.layers).toHaveLength(1));

    const before: Nullable<IEquipmentSheetPicture> = view.next;

    mockRedraws();
    revoke.mockClear();
    service.redraw("wpn_ak74");
    await waitFor(() => expect(view.next).not.toBe(before));

    expect(view.next?.image).toBe(before?.image);
    expect(view.next?.layers[0].image).not.toBe(before?.layers[0].image);
    expect(listMockBulkCalls(ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE).map(({ imageId }) => imageId)).toEqual([
      "ground",
      "wpn_ak74",
      "drawn-again-1",
    ]);
    await waitFor(() => expect(revoke).toHaveBeenCalledTimes(1));
  });

  it("draws items saved one after another each on the sheet the last one made", async () => {
    const { service } = mockServices();

    await service.make();

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws();

    service.redraw("wpn_ak74");
    service.redraw("bread");
    await waitFor(() => expect(service.isBusy).toBe(false));

    expect(asked.map(({ section }) => section)).toEqual(["wpn_ak74", "bread"]);
    expect(asked[1].draftId).toBe(asked[0].sessionId);
  });

  it.each([
    { label: "the new sheet once it is made", isMade: true },
    { label: "the one made before where making it is stopped", isMade: false },
  ])("draws an item saved meanwhile on $label", async ({ isMade }) => {
    const { service } = mockServices();

    await service.make();

    const composed: Array<SpriteEquipmentComposeRequest> = [];
    let finish: () => void = noop;

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws({
      [ESpriteEquipmentCommand.COMPOSE_SPRITE]: async ({ request }: { request: SpriteEquipmentComposeRequest }) => {
        composed.push(request);
        await new Promise<void>((resolve) => (finish = resolve));

        return isMade
          ? {
              draft: mockEquipmentSheetDraft(SHEET_ID, { entries: [mockEquipmentDraftEntry("wpn_ak74")] }),
              outcome: EJobOutcome.COMPLETED,
              sessionId: request.sessionId,
            }
          : { draft: null, outcome: EJobOutcome.CANCELLED, sessionId: null };
      },
    });

    const making: Promise<unknown> = flowResult(service.make());

    await waitFor(() => expect(composed).toHaveLength(1));
    service.redraw("wpn_ak74");
    expect(asked).toHaveLength(0);

    finish();
    await making;
    await waitFor(() => expect(asked).toHaveLength(1));

    expect(asked[0].draftId === composed[0].sessionId).toBe(isMade);
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("drawn-again-1"));
  });

  it("asks the next sheet for an image lost with the one it was first asked of", async () => {
    const { service, view } = mockServices();
    const losing: Array<() => void> = [];

    mockIpcBulkRoutes({
      [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: () =>
        new Promise((_, reject) => losing.push(() => reject(new Error("No such sheet")))),
    });
    await service.make();
    await waitFor(() => expect(listMockBulkCalls(ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE)).toHaveLength(2));

    mockRedraws();
    mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]) });
    service.redraw("wpn_ak74");
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("drawn-again-1"));
    losing.forEach((lose: () => void) => lose());

    await waitFor(() => expect(view.next?.layers).toHaveLength(1));
  });

  it("keeps the slot picked under another one as it is drawn again", async () => {
    const { service, view } = mockServices();
    const entries: Array<EquipmentDraftEntry> = [
      mockEquipmentDraftEntry("wpn_ak74", { cells: { height: 2, width: 6, x: 0, y: 0 } }),
      mockEquipmentDraftEntry("bread", { cells: { height: 1, width: 1, x: 0, y: 0 } }),
    ];

    mockIpcCommands({
      [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
      [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => ({
        draft: mockEquipmentSheetDraft(SHEET_ID, { entries }),
        outcome: EJobOutcome.COMPLETED,
        sessionId: request.sessionId,
      }),
      [ESpriteEquipmentCommand.REDRAW_DRAFT]: () =>
        mockEquipmentSheetDraft(SHEET_ID, {
          entries: entries.map(({ imageId, picture }) => ({ imageId: `${imageId}-again`, picture: { ...picture } })),
        }),
    });
    await service.make();
    view.selectSlot(view.slots.find(({ section }) => section === "wpn_ak74") as IEquipmentDraftSlot);
    service.redraw("wpn_ak74");
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("wpn_ak74-again"));

    expect(view.selectedSlot?.section).toBe("wpn_ak74");
  });

  it("lets a new sheet go as the one it was made for is read again", async () => {
    const { editor, service } = mockServices();

    await service.make();
    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata(), "reloaded-sheet");

    expect(service.draft).toBeNull();
    await waitFor(() => expect(listCalls(ESpriteEquipmentCommand.CLOSE_DRAFT)).toHaveLength(1));
  });

  it.each([
    {
      label: "stopped",
      answer: () => Promise.resolve({ draft: null, outcome: EJobOutcome.CANCELLED, sessionId: null }),
    },
    { label: "failed", answer: () => Promise.reject(new Error("the renderer stopped")) },
  ])("keeps the sheet made before where making another $label", async ({ answer }) => {
    const { service } = mockServices();

    await service.make();

    const held: Nullable<EquipmentSheetDraftMetadata> = service.draft;

    mockIpcCommands({ [ESpriteEquipmentCommand.COMPOSE_SPRITE]: answer });
    await service.make();

    expect(held).not.toBeNull();
    expect(service.draft).toBe(held);
    expect(listCalls(ESpriteEquipmentCommand.CLOSE_DRAFT)).toHaveLength(0);
  });

  it("makes nothing from a sheet that has no items of its own", async () => {
    const { editor, service } = mockServices();

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ canCompose: false }), SHEET_ID);
    await service.make();

    expect(service.draft).toBeNull();
    expect(service.compose.error).toBeNull();
  });

  it.each([
    { label: "reads the open sheet again after saving over it", path: null, refreshes: 1 },
    { label: "leaves the open sheet alone after saving beside it", path: "C:\\out\\sheet.png", refreshes: 0 },
  ])("$label", async ({ path, refreshes }: { path: Nullable<string>; refreshes: number }) => {
    const { editor, service } = mockServices();

    jest.mocked(save).mockResolvedValue(path ?? (editor.sprite.value?.location.writeTarget as string));

    await service.make();
    await service.save();

    expect(listCalls(ESpriteEquipmentCommand.SAVE_DRAFT)).toHaveLength(1);
    expect(listCalls(ESpriteEquipmentCommand.RELOAD_SPRITE)).toHaveLength(refreshes);
  });

  it("writes the sheet shown as the dialog closes, an item of it drawn again meanwhile", async () => {
    const { service } = mockServices();

    await service.make();

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws();

    jest.mocked(save).mockImplementation(async () => {
      service.redraw("wpn_ak74");
      await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("drawn-again-1"));

      return "C:\\out\\sheet.png";
    });
    await service.save();

    expect(listCalls(ESpriteEquipmentCommand.SAVE_DRAFT)).toEqual([
      [expect.anything(), expect.objectContaining({ sessionId: asked[0].sessionId })],
    ]);
  });

  it("writes nothing where the dialog is dismissed", async () => {
    const { service } = mockServices();

    jest.mocked(save).mockResolvedValue(null);

    await service.make();
    await service.save();

    expect(listCalls(ESpriteEquipmentCommand.SAVE_DRAFT)).toHaveLength(0);
  });
});
