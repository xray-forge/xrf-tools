import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { save } from "@tauri-apps/plugin-dialog";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { mockInvoke, mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSheetDraftMetadata, SpriteEquipmentComposeRequest } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { JobsService } from "@/core/jobs/services/jobs.service";
import {
  mockEquipmentSheetDraft,
  mockEquipmentSheetPicture,
  mockEquipmentSpriteMetadata,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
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
        pictures: [mockEquipmentSheetPicture("wpn_ak74")],
      }),
      outcome: EJobOutcome.COMPLETED,
      sessionId: request.sessionId,
    }),
    [ESpriteEquipmentCommand.RELOAD_SPRITE]: mockSessionResponse(mockEquipmentSpriteMetadata()),
    [ESpriteEquipmentCommand.SAVE_DRAFT]: null,
  });
  mockIpcBulkRoutes({ [ESpriteEquipmentBulkRoute.READ_DRAFT]: new Uint8Array([0x89, 0x50]) });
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

function listCalls(asked: ESpriteEquipmentCommand): Array<unknown> {
  return mockInvoke.mock.calls.filter(([command]) => command === asked);
}

describe("EquipmentDraftService", () => {
  beforeEach(() => {
    resetMockInvoke();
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
    expect(view.shown?.image).toBe(service.picture.value);

    view.setCompared(true);
    expect(view.shown?.image).toBe(view.current?.image);

    view.setCompared(false);
    service.discard();
    expect(view.next).toBeNull();
    expect(view.shown?.image).toBe(view.current?.image);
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

  it("writes nothing where the dialog is dismissed", async () => {
    const { service } = mockServices();

    jest.mocked(save).mockResolvedValue(null);

    await service.make();
    await service.save();

    expect(listCalls(ESpriteEquipmentCommand.SAVE_DRAFT)).toHaveLength(0);
  });
});
