import { beforeEach, describe, expect, it, jest } from "@jest/globals";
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
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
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
import { mockItemCommands, mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSaveService } from "@/tools/sprite-equipment-editor/services/equipment-save";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDraftService } from "./equipment-draft.service";

const SHEET_ID: string = "open-sheet";

/** How the configs draw each item saved, by section. */
const CONFIGS: Map<string, IconRenderConfig> = new Map();

function mockServices(): {
  document: EquipmentDocumentService;
  editor: SpriteEquipmentEditorService;
  save: EquipmentSaveService;
  service: EquipmentDraftService;
  view: EquipmentSheetViewService;
} {
  mockIpcCommands({
    ...mockItemCommands(CONFIGS),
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
  });
  mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]) });
  mockImageLoading();

  const container: Container = mockContainer([
    JobsService,
    AssetService,
    SpriteEquipmentPackerService,
    SpriteEquipmentEditorService,
    EquipmentGridService,
    EquipmentDocumentService,
    EquipmentDraftService,
    EquipmentSaveService,
    EquipmentSheetViewService,
    EquipmentPictureService,
  ]);
  const editor: SpriteEquipmentEditorService = container.get(SpriteEquipmentEditorService);

  mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata(), SHEET_ID);

  const document: EquipmentDocumentService = container.get(EquipmentDocumentService);
  const service: EquipmentDraftService = container.get(EquipmentDraftService);

  document.onProvision();
  service.onProvision();

  return {
    document,
    editor,
    save: container.get(EquipmentSaveService),
    service,
    view: container.get(EquipmentSheetViewService),
  };
}

/**
 * Turns an item as one step, reading it first where it is not read.
 *
 * @param document - The tool's document.
 * @param section - The item.
 * @param yaw - How far it is turned.
 */
async function turn(document: EquipmentDocumentService, section: string, yaw: number): Promise<void> {
  document.look(section);
  await waitFor(() => expect(document.getRender(section)).not.toBeNull());

  const render: IconRenderConfig = document.getRender(section) as IconRenderConfig;

  document.document.edit(`Change yaw of ${section}`, () =>
    document.renders.change({ [section]: { ...render, view: { ...render.view, yaw } } })
  );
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
    ...mockItemCommands(CONFIGS),
    [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
    [ESpriteEquipmentCommand.REDRAW_DRAFT]: ({ request }: { request: SpriteEquipmentRedrawRequest }) => {
      asked.push(request);

      return mockEquipmentSheetDraft(SHEET_ID, {
        edits: request.edits,
        entries: [mockEquipmentDraftEntry("wpn_ak74", {}, `drawn-again-${asked.length}`)],
      });
    },
    [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(mockEquipmentSpriteMetadata()),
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
    CONFIGS.clear();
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
    const { document, service, view } = mockServices();
    const revoke = jest.spyOn(URL, "revokeObjectURL");

    await service.make();
    await waitFor(() => expect(view.next?.layers).toHaveLength(1));

    const before: Nullable<IEquipmentSheetPicture> = view.next;

    mockRedraws();
    revoke.mockClear();
    await turn(document, "wpn_ak74", 30);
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

  it("draws a new sheet as the document says, saved or not", async () => {
    const { document, service } = mockServices();
    const composed: Array<SpriteEquipmentComposeRequest> = [];

    await turn(document, "wpn_ak74", 30);
    mockIpcCommands({
      [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
      [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => {
        composed.push(request);

        return {
          draft: mockEquipmentSheetDraft(SHEET_ID),
          outcome: EJobOutcome.COMPLETED,
          sessionId: request.sessionId,
        };
      },
    });
    await service.make();

    expect(composed[0].unsaved.wpn_ak74?.view.yaw).toBe(30);
  });

  it("draws every item changed while edits rest in one call, the latest value alone, on the last sheet made", async () => {
    const { document, service } = mockServices();

    await service.make();
    await turn(document, "bread", 5);

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws();

    await turn(document, "wpn_ak74", 10);
    await turn(document, "wpn_ak74", 20);
    await turn(document, "bread", 40);
    await waitFor(() => expect(asked).toHaveLength(1));
    await waitFor(() => expect(service.isBusy).toBe(false));

    expect(asked[0].sections.sort()).toEqual(["bread", "wpn_ak74"]);
    expect(asked[0].unsaved.wpn_ak74?.view.yaw).toBe(20);

    document.document.history.undo();
    await waitFor(() => expect(asked).toHaveLength(2));

    expect(asked[1].draftId).toBe(asked[0].sessionId);
  });

  it("draws the new sheet again with the slots laid and picked as the document says, and is written only then", async () => {
    const { document, service } = mockServices();

    await service.make();

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws();

    document.document.step("Show wpn_ak74 in its slot", () => document.picks.change({ wpn_ak74: true }));

    expect(service.isReady).toBe(false);
    await waitFor(() => expect(asked).toHaveLength(1));
    await waitFor(() => expect(service.isReady).toBe(true));

    expect(asked[0].sections).toEqual([]);
    expect(asked[0].edits).toEqual({ picks: ["wpn_ak74"], places: [], size: null });
    expect(service.draft?.edits.picks).toEqual(["wpn_ak74"]);

    document.document.history.undo();
    await waitFor(() => expect(asked).toHaveLength(2));

    expect(asked[1].edits.picks).toEqual([]);
  });

  it("marks the items of a redraw that fails and goes on, drawing each again as it next changes", async () => {
    const { document, service } = mockServices();

    await service.make();

    let isFailing: boolean = true;
    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws({
      [ESpriteEquipmentCommand.REDRAW_DRAFT]: ({ request }: { request: SpriteEquipmentRedrawRequest }) => {
        asked.push(request);

        if (isFailing) {
          throw new Error("the model is gone");
        }

        return mockEquipmentSheetDraft(SHEET_ID, { entries: [mockEquipmentDraftEntry("wpn_ak74")] });
      },
    });

    await turn(document, "wpn_ak74", 30);
    await waitFor(() => expect(service.findFailure("wpn_ak74")).toContain("the model is gone"));
    await waitFor(() => expect(service.isBusy).toBe(false));
    expect(asked).toHaveLength(1);

    isFailing = false;
    await turn(document, "wpn_ak74", 40);
    await waitFor(() => expect(asked).toHaveLength(2));
    await waitFor(() => expect(service.findFailure("wpn_ak74")).toBeNull());
    expect(asked[1].unsaved.wpn_ak74?.view.yaw).toBe(40);
  });

  it("is written by the save as drawn, once its items are drawn again", async () => {
    const { document, save, service } = mockServices();

    await service.make();

    const asked: Array<SpriteEquipmentRedrawRequest> = mockRedraws();

    await turn(document, "wpn_ak74", 30);
    expect(save.published.canSave).toBe(false);
    await waitFor(() => expect(asked).toHaveLength(1));
    await waitFor(() => expect(save.published.canSave).toBe(true));

    const saving: Promise<boolean> = save.save();

    await waitFor(() => expect(save.confirmation).not.toBeNull());
    save.answer(true);

    expect(await saving).toBe(true);
    expect(listCalls(ESpriteEquipmentCommand.SAVE_ITEMS)).toEqual([
      [expect.anything(), { request: expect.objectContaining({ draftId: asked[0].sessionId }) }],
    ]);
    expect(CONFIGS.get("wpn_ak74")?.view.yaw).toBe(30);
    expect(listCalls(ESpriteEquipmentCommand.RELOAD_SPRITE)).toHaveLength(1);
    expect(document.made).toBeNull();
  });

  it.each([
    { label: "the new sheet once it is made", isMade: true },
    { label: "the one made before where making it is stopped", isMade: false },
  ])("draws an item changed meanwhile on $label", async ({ isMade }) => {
    const { document, service } = mockServices();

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
    await turn(document, "wpn_ak74", 30);
    expect(asked).toHaveLength(0);

    finish();
    await making;
    await waitFor(() => expect(asked).toHaveLength(1));

    expect(asked[0].draftId === composed[0].sessionId).toBe(isMade);
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("drawn-again-1"));
  });

  it("asks the next sheet for an image lost with the one it was first asked of", async () => {
    const { document, service, view } = mockServices();
    const losing: Array<() => void> = [];

    mockIpcBulkRoutes({
      [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: () =>
        new Promise((_, reject) => losing.push(() => reject(new Error("No such sheet")))),
    });
    await service.make();
    await waitFor(() => expect(listMockBulkCalls(ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE)).toHaveLength(2));

    mockRedraws();
    mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]) });
    await turn(document, "wpn_ak74", 30);
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("drawn-again-1"));
    losing.forEach((lose: () => void) => lose());

    await waitFor(() => expect(view.next?.layers).toHaveLength(1));
  });

  it("keeps the slot picked under another one as it is drawn again", async () => {
    const { document, service, view } = mockServices();
    const entries: Array<EquipmentDraftEntry> = [
      mockEquipmentDraftEntry("wpn_ak74", { cells: { height: 2, width: 6, x: 0, y: 0 } }),
      mockEquipmentDraftEntry("bread", { cells: { height: 1, width: 1, x: 0, y: 0 } }),
    ];

    mockIpcCommands({
      ...mockItemCommands(CONFIGS),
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
    await turn(document, "wpn_ak74", 30);
    await waitFor(() => expect(service.draft?.entries[0].imageId).toBe("wpn_ak74-again"));

    expect(view.selectedSlot?.section).toBe("wpn_ak74");
  });

  it("lets a new sheet go as the one it was made for is read again, and makes it anew for the document", async () => {
    const { editor, service } = mockServices();

    await service.make();
    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata(), "reloaded-sheet");

    expect(service.draft).toBeNull();
    await waitFor(() => expect(listCalls(ESpriteEquipmentCommand.CLOSE_DRAFT)).toHaveLength(1));
    await waitFor(() => expect(service.draft?.sheetId).toBe("reloaded-sheet"));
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

  it("is made as a step: an undo shows the open sheet's pictures, a redo the same new sheet, made once", async () => {
    const { document, service, view } = mockServices();

    await service.make();
    await waitFor(() => expect(view.isDraftShown).toBe(true));

    const held: Nullable<EquipmentSheetDraftMetadata> = service.draft;

    expect(document.document.history.undoLabel).toBe("Make new sheet");
    expect(document.document.unsavedCount).toBe(1);

    document.document.history.undo();
    expect(service.draft).toBeNull();
    expect(view.isDraftShown).toBe(false);
    expect(document.document.unsavedCount).toBe(0);

    document.document.history.redo();
    expect(service.draft).toBe(held);
    expect(listCalls(ESpriteEquipmentCommand.COMPOSE_SPRITE)).toHaveLength(1);
  });

  it("makes again, as no step, the new sheet an undo asks for that is no longer kept", async () => {
    const { document, service } = mockServices();

    await service.make();
    service.setDensity(200);
    await service.make();
    document.document.history.undo();

    await waitFor(() => expect(service.draft?.density).toBe(VANILLA_ICON_CELL_SIZE));
    expect(listCalls(ESpriteEquipmentCommand.COMPOSE_SPRITE)).toHaveLength(3);
    expect(document.document.history.undoLabel).toBe("Make new sheet");
    expect(document.document.history.redoLabel).toBe("Make new sheet");
  });

  it("takes the open sheet's pictures again as a step, keeping the new sheet for an undo", async () => {
    const { document, service } = mockServices();

    await service.make();

    const held: Nullable<EquipmentSheetDraftMetadata> = service.draft;

    document.document.history.seal();
    service.discard();
    expect(service.draft).toBeNull();
    expect(document.document.history.undoLabel).toBe("Discard new sheet");

    document.document.history.undo();
    expect(service.draft).toBe(held);
    expect(listCalls(ESpriteEquipmentCommand.CLOSE_DRAFT)).toHaveLength(0);
  });
});
