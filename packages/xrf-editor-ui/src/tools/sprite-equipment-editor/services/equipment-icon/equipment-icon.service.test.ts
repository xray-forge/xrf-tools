import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { EItemsBulkRoute } from "@xrf/ipc/commands/items-bulk";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { mockInvoke, mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteOpen, SpriteEquipmentComposeRequest } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { AssetService } from "@/core/assets/services";
import { DEFAULT_ICON_SETTINGS } from "@/core/icons/lib/icon-settings";
import { JobsService } from "@/core/jobs/services/jobs.service";
import {
  mockEquipmentDraftEntry,
  mockEquipmentSheetDraft,
  mockEquipmentSprite,
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
  mockRect,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockImageLoading } from "@/fixtures/mocks/image.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { mockItemCommands, mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentIconService } from "./equipment-icon.service";

const RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74", { cells: mockRect({ width: 5, height: 2 }) });
const QUEST_RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74_quest", { cells: RIFLE.cells });
const BREAD: EquipmentSprite = mockEquipmentSprite("bread", { cells: mockRect({ x: 6 }) });

interface IMockedServices {
  document: EquipmentDocumentService;
  draft: EquipmentDraftService;
  grid: EquipmentGridService;
  service: EquipmentIconService;
}

/** The services over a sheet of two rifles in one slot and a bread. */
function mockServices(
  visual: string | null = "meshes\\item.ogf",
  open: EquipmentSpriteOpen = mockEquipmentSpriteOpen()
): IMockedServices {
  mockIpcCommands({
    ...mockItemCommands(new Map(), visual),
    [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
    [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => ({
      draft: mockEquipmentSheetDraft(request.sheetId, {
        entries: [mockEquipmentDraftEntry("wpn_ak74_quest", { cells: RIFLE.cells })],
      }),
      outcome: EJobOutcome.COMPLETED,
      sessionId: request.sessionId,
    }),
  });
  mockIpcBulkRoutes({
    [EItemsBulkRoute.DRAW_ICON]: new Uint8Array([0x89, 0x50]),
    [ESpriteEquipmentBulkRoute.READ_DRAFT_IMAGE]: new Uint8Array([0x89, 0x50]),
  });
  mockImageLoading();

  const container: Container = mockContainer([
    JobsService,
    AssetService,
    SpriteEquipmentPackerService,
    SpriteEquipmentEditorService,
    EquipmentGridService,
    EquipmentDocumentService,
    EquipmentDraftService,
    EquipmentSheetViewService,
    EquipmentPictureService,
    EquipmentIconService,
  ]);

  mockShownEquipmentSprite(
    container.get(SpriteEquipmentEditorService),
    mockEquipmentSpriteMetadata({ open, sprites: [RIFLE, QUEST_RIFLE, BREAD] }),
    "open-sheet"
  );

  const document: EquipmentDocumentService = container.get(EquipmentDocumentService);
  const service: EquipmentIconService = container.get(EquipmentIconService);

  document.onProvision();
  service.onProvision();

  return { document, draft: container.get(EquipmentDraftService), grid: container.get(EquipmentGridService), service };
}

function listCalls(asked: string): Array<unknown> {
  return mockInvoke.mock.calls.filter(([command]) => command === asked).map(([, args]) => args);
}

describe("EquipmentIconService", () => {
  beforeEach(() => {
    resetMockInvoke();
    URL.createObjectURL = jest.fn(() => "blob:icon");
    URL.revokeObjectURL = jest.fn();
  });

  it("applies its mobx annotations", () => {
    const { service } = mockServices();

    expect(isComputedProp(service, "item")).toBe(true);
    expect(isComputedProp(service, "settings")).toBe(true);
  });

  it("reads nothing until looked at, then the item picked and its icon", async () => {
    const { grid, service } = mockServices();

    grid.revealSprite(QUEST_RIFLE);
    expect(listCalls(ESpriteEquipmentCommand.READ_ITEMS)).toHaveLength(0);

    service.setShown(true);
    await waitFor(() => expect(service.item?.item.section).toBe("wpn_ak74_quest"));
    await waitFor(() => expect(service.picture.value).toBe("blob:icon"));
    expect(service.settings).toEqual(DEFAULT_ICON_SETTINGS);
  });

  it("takes the item a slot of the new sheet shows, or else the first in it, until another is selected", async () => {
    const { draft, grid, service } = mockServices();

    grid.selectCell([1, 3]);
    expect(service.sprite).toBe(RIFLE);

    await draft.make();
    expect(service.sprite).toBe(QUEST_RIFLE);

    service.select("wpn_ak74");
    expect(service.sprite).toBe(RIFLE);
  });

  it("makes each change a step named after the item and the setting, and discards an item's as one more", async () => {
    const { document, grid, service } = mockServices();

    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());

    // The shell seals a step as a control is let go; clicks follow one another here.
    const { history } = document.document;

    service.change({ yaw: 33 });
    history.seal();
    expect(history.undoLabel).toBe("Change yaw of wpn_ak74");
    expect(service.isChanged).toBe(true);

    service.reset();
    history.seal();
    expect(history.undoLabel).toBe("Reset icon of wpn_ak74");

    service.change({ pitch: 12 });
    history.seal();
    service.revert();
    expect(history.undoLabel).toBe("Discard changes of wpn_ak74");
    expect(service.isChanged).toBe(false);

    history.undo();
    expect(service.settings?.pitch).toBe(12);
  });

  it("keeps what is changed of an item while another is looked at", async () => {
    const { grid, service } = mockServices();

    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });

    grid.revealSprite(BREAD);
    await waitFor(() => expect(service.item?.item.section).toBe("bread"));
    expect(service.isChanged).toBe(false);

    grid.revealSprite(RIFLE);
    expect(service.settings?.yaw).toBe(33);
  });

  it("changes nothing of configs patched by DLTX files", async () => {
    const { document, grid, service } = mockServices("meshes\\item.ogf", mockEquipmentSpriteOpen({ isDltx: true }));

    grid.revealSprite(BREAD);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });

    expect(document.document.unsavedCount).toBe(0);
  });

  it("draws nothing of an item that names no model", async () => {
    const { grid, service } = mockServices(null);

    grid.revealSprite(BREAD);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());

    expect(service.hasModel).toBe(false);
    expect(service.picture.isLoading).toBe(false);
  });
});
