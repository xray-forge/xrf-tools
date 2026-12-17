import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { flowResult, isComputedProp } from "@wirestate/mobx";
import { EItemsCommand } from "@xrf/ipc/commands/items";
import { EItemsBulkRoute } from "@xrf/ipc/commands/items-bulk";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { ESpriteEquipmentBulkRoute } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { mockInvoke, mockIpcBulkRoutes, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { ItemRequest } from "@xrf/ipc/types/xrf-editor-items";
import {
  EquipmentSpriteOpen,
  SpriteEquipmentComposeRequest,
  SpriteEquipmentRedrawRequest,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";

import { AssetService } from "@/core/assets/services";
import { mockIconSettings, mockItem } from "@/core/icons/fixtures/item.mocks";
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
import { mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentIconService } from "./equipment-icon.service";

const RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74", { cells: mockRect({ width: 5, height: 2 }) });
const QUEST_RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74_quest", { cells: RIFLE.cells });
const BREAD: EquipmentSprite = mockEquipmentSprite("bread", { cells: mockRect({ x: 6 }) });

interface IMockedServices {
  draft: EquipmentDraftService;
  editor: SpriteEquipmentEditorService;
  grid: EquipmentGridService;
  service: EquipmentIconService;
}

/** The services over a sheet of two rifles in one slot and a bread, whose configs keep what is saved. */
function mockServices(visual: string | null = "meshes\\item.ogf"): IMockedServices {
  const saved: Map<string, IconRenderConfig> = new Map();

  mockIpcCommands({
    [EItemsCommand.READ_ICON]: ({ item }: { item: ItemRequest }) =>
      mockIconSettings(mockItem(item.section, { visual }), saved.get(item.section)),
    [EItemsCommand.SAVE_ICON_RENDER]: ({ item, render }: { item: ItemRequest; render: IconRenderConfig }) => {
      saved.set(item.section, render);

      return { path: "configs\\weapons.ltx", section: `icon_${item.section}` };
    },
    [ESpriteEquipmentCommand.CLOSE_DRAFT]: undefined,
    [ESpriteEquipmentCommand.COMPOSE_SPRITE]: ({ request }: { request: SpriteEquipmentComposeRequest }) => ({
      draft: mockEquipmentSheetDraft(request.sheetId, {
        entries: [mockEquipmentDraftEntry("wpn_ak74_quest", { cells: RIFLE.cells })],
      }),
      outcome: EJobOutcome.COMPLETED,
      sessionId: request.sessionId,
    }),
    [ESpriteEquipmentCommand.REDRAW_DRAFT]: () => mockEquipmentSheetDraft("open-sheet", { width: 2000 }),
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
    EquipmentDraftService,
    EquipmentSheetViewService,
    EquipmentIconService,
  ]);

  mockShownEquipmentSprite(
    container.get(SpriteEquipmentEditorService),
    mockEquipmentSpriteMetadata({ sprites: [RIFLE, QUEST_RIFLE, BREAD] }),
    "open-sheet"
  );

  const service: EquipmentIconService = container.get(EquipmentIconService);

  service.onProvision();

  return {
    draft: container.get(EquipmentDraftService),
    editor: container.get(SpriteEquipmentEditorService),
    grid: container.get(EquipmentGridService),
    service,
  };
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
    expect(listCalls(EItemsCommand.READ_ICON)).toHaveLength(0);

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

  it("keeps what is changed of an item while another is looked at, and gives it up once undone", async () => {
    const { grid, service } = mockServices();

    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });
    expect(service.isChanged).toBe(true);

    grid.revealSprite(BREAD);
    await waitFor(() => expect(service.item?.item.section).toBe("bread"));
    expect(service.isChanged).toBe(false);

    grid.revealSprite(RIFLE);
    await waitFor(() => expect(service.settings?.yaw).toBe(33));

    service.revert();
    expect(service.isChanged).toBe(false);
  });

  it("saves into the configs, then draws the item on the new sheet again", async () => {
    const { draft, grid, service } = mockServices();

    await draft.make();
    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });
    await service.save();

    expect(listCalls(EItemsCommand.SAVE_ICON_RENDER)).toEqual([
      expect.objectContaining({ render: expect.objectContaining({ view: expect.objectContaining({ yaw: 33 }) }) }),
    ]);
    expect(service.settings?.yaw).toBe(33);
    expect(service.isChanged).toBe(false);

    const [{ request }] = listCalls(ESpriteEquipmentCommand.REDRAW_DRAFT) as [
      { request: SpriteEquipmentRedrawRequest },
    ];

    expect(request.section).toBe("wpn_ak74");
    await waitFor(() => expect(draft.draft?.width).toBe(2000));
  });

  it("draws what is saved on the new sheet though another item is picked at once", async () => {
    const { draft, grid, service } = mockServices();

    await draft.make();
    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });

    const saved: Promise<unknown> = flowResult(service.save());

    await waitFor(() => expect(listCalls(EItemsCommand.READ_ICON)).toHaveLength(2));
    grid.revealSprite(BREAD);
    await saved;

    expect(listCalls(ESpriteEquipmentCommand.REDRAW_DRAFT)).toHaveLength(1);
    await waitFor(() => expect(service.item?.item.section).toBe("bread"));

    grid.revealSprite(RIFLE);
    await waitFor(() => expect(service.settings?.yaw).toBe(33));
    expect(service.isChanged).toBe(false);
  });

  it("keeps what is changed as the sheet is read again, and forgets it once another is opened", async () => {
    const { editor, grid, service } = mockServices();

    grid.revealSprite(RIFLE);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [RIFLE] }), "read-again");
    expect(service.isChanged).toBe(true);

    const open: EquipmentSpriteOpen = mockEquipmentSpriteOpen({ isDltx: true });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ open, sprites: [RIFLE] }), "another");
    await waitFor(() => expect(service.item).not.toBeNull());
    expect(service.isChanged).toBe(false);
  });

  it("keeps what is changed where saving it is refused", async () => {
    const { grid, service } = mockServices();

    mockIpcCommands({
      [EItemsCommand.READ_ICON]: () => mockIconSettings(mockItem("bread", { visual: "meshes\\bread.ogf" })),
      [EItemsCommand.SAVE_ICON_RENDER]: () => {
        throw new Error("the file is archived");
      },
    });
    grid.revealSprite(BREAD);
    service.setShown(true);
    await waitFor(() => expect(service.item).not.toBeNull());
    service.change({ yaw: 33 });
    await service.save();

    expect(service.saving.error?.message).toContain("archived");
    expect(service.isChanged).toBe(true);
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
