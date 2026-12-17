import { beforeEach, describe, expect, it } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { CommandBus, Container } from "@wirestate/core";
import { isComputedProp } from "@wirestate/mobx";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteOpen } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { JobsService } from "@/core/jobs/services/jobs.service";
import { PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import {
  mockEquipmentSprite,
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
  mockRect,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockContainer } from "@/fixtures/utils/container";
import { mockItemCommands, mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EEquipmentPanelId } from "@/tools/sprite-equipment-editor/lib/panels/equipment-panel-id";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

import { EquipmentDocumentService } from "./equipment-document.service";

const RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74", { cells: mockRect({ width: 5, height: 2 }) });
const BREAD: EquipmentSprite = mockEquipmentSprite("bread", { cells: mockRect({ x: 6 }) });
const OLD_BREAD: EquipmentSprite = mockEquipmentSprite("bread_old", { cells: mockRect({ x: 7 }) });

/** The model every item names, and the sections each item is drawn as while its own says nothing. */
const VISUAL: string = "meshes\\item.ogf";
const FOLLOWS: Record<string, Array<string>> = { bread_new: ["bread_old", "bread"], bread_old: ["bread"] };

interface IMockedServices {
  commandBus: CommandBus;
  configs: Map<string, IconRenderConfig>;
  editor: SpriteEquipmentEditorService;
  grid: EquipmentGridService;
  service: EquipmentDocumentService;
}

/** The services over a sheet of a rifle, a bread and an old bread drawn as the bread is, whose configs keep saves. */
function mockServices(open: EquipmentSpriteOpen = mockEquipmentSpriteOpen()): IMockedServices {
  const configs: Map<string, IconRenderConfig> = new Map();

  mockIpcCommands(mockItemCommands(configs, VISUAL, FOLLOWS));

  const container: Container = mockContainer([
    JobsService,
    AssetService,
    SpriteEquipmentPackerService,
    SpriteEquipmentEditorService,
    EquipmentGridService,
    EquipmentDocumentService,
  ]);
  const editor: SpriteEquipmentEditorService = container.get(SpriteEquipmentEditorService);

  mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ open, sprites: [RIFLE, BREAD, OLD_BREAD] }), "sheet");

  const service: EquipmentDocumentService = container.get(EquipmentDocumentService);

  service.onProvision();

  return { commandBus: container.get(CommandBus), configs, editor, grid: container.get(EquipmentGridService), service };
}

/** Reads the items `sections`, one looked at after another. */
async function read(service: EquipmentDocumentService, ...sections: Array<string>): Promise<void> {
  for (const section of sections) {
    service.look(section);
    await waitFor(() => expect(service.getRender(section)).not.toBeNull());
  }
}

/** Turns an item as one step. */
function turn(service: EquipmentDocumentService, section: string, yaw: number): void {
  const render: IconRenderConfig = service.getRender(section) as IconRenderConfig;

  service.document.edit(`Change yaw of ${section}`, () =>
    service.renders.change({ [section]: { ...render, view: { ...render.view, yaw } } })
  );
  service.document.history.seal();
}

function getYaw(service: EquipmentDocumentService, section: string): Nullable<number> {
  return service.getRender(section)?.view.yaw ?? null;
}

function listSaves(): Array<Array<ItemRenderChange>> {
  return mockInvoke.mock.calls
    .filter(([command]) => command === ESpriteEquipmentCommand.SAVE_ITEMS)
    .map(([, args]) => (args as { renders: Array<ItemRenderChange> }).renders);
}

function countReads(): number {
  return mockInvoke.mock.calls.filter(([command]) => command === ESpriteEquipmentCommand.READ_ITEMS).length;
}

describe("EquipmentDocumentService", () => {
  beforeEach(() => {
    resetMockInvoke();
  });

  it("applies its mobx annotations", () => {
    const { service } = mockServices();

    expect(isComputedProp(service, "looks")).toBe(true);
    expect(isComputedProp(service, "canEdit")).toBe(true);
  });

  it("reads an item as it is looked at, and only once", async () => {
    const { service } = mockServices();

    await read(service, "wpn_ak74", "bread", "wpn_ak74");

    expect(countReads()).toBe(2);
    expect([...service.looks.keys()]).toEqual(["wpn_ak74", "bread"]);
  });

  it("draws an item as its own change, else as the first changed one it follows, else as its configs say", async () => {
    const { service } = mockServices();

    await read(service, "bread", "bread_old", "bread_new", "wpn_ak74");

    const configured: Nullable<number> = getYaw(service, "wpn_ak74");

    turn(service, "bread", 40);
    turn(service, "bread_new", 10);

    expect(["bread", "bread_old", "bread_new", "wpn_ak74"].map((it: string) => getYaw(service, it))).toEqual([
      40,
      40,
      10,
      configured,
    ]);
  });

  it("saves every changed item at once, answered as the files then say, and undoes past the save", async () => {
    const { configs, service } = mockServices();

    await read(service, "wpn_ak74", "bread", "bread_old");
    turn(service, "wpn_ak74", 30);
    turn(service, "bread", 40);

    const reads: number = countReads();

    expect(await service.document.save()).toBe(true);
    expect(countReads()).toBe(reads);
    expect(listSaves()).toEqual([
      [
        expect.objectContaining({ read: expect.objectContaining({ visual: null }), section: "wpn_ak74" }),
        expect.objectContaining({ section: "bread" }),
      ],
    ]);
    expect(configs.get("bread")?.view.yaw).toBe(40);
    expect(service.document.source?.items.get("bread_old")?.configured.view.yaw).toBe(40);
    expect(service.document.unsavedCount).toBe(0);

    service.document.history.undo();
    expect(getYaw(service, "bread")).not.toBe(40);
    expect(service.document.unsavedCount).toBe(1);
    expect(service.document.history.undoLabel).toBe("Change yaw of wpn_ak74");
  });

  it("keeps what is changed where saving it is refused", async () => {
    const { service } = mockServices();

    await read(service, "bread");
    turn(service, "bread", 40);
    mockIpcCommands({
      [ESpriteEquipmentCommand.SAVE_ITEMS]: () => {
        throw new Error("the file is archived");
      },
    });

    expect(await service.document.save()).toBe(false);
    expect(service.saving.error?.message).toContain("archived");
    expect(getYaw(service, "bread")).toBe(40);
  });

  it("picks the item an undo changes and opens the panel showing it", async () => {
    const { commandBus, grid, service } = mockServices();
    const opened: Array<unknown> = [];

    commandBus.register(PANEL_SET_ACTIVE_COMMAND, (command: unknown) => void opened.push(command));
    await read(service, "bread");
    turn(service, "bread", 40);
    grid.revealSprite(RIFLE);

    service.document.history.undo();

    expect(grid.selectedSprite?.section).toBe("bread");
    expect(opened).toEqual([{ panelId: EEquipmentPanelId.ICON, side: "right" }]);
  });

  it("keeps what is changed as the sheet is read again, reading its items again, and forgets it for another", async () => {
    const { editor, service } = mockServices();

    await read(service, "bread");
    turn(service, "bread", 40);

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD] }), "read-again");
    await waitFor(() => expect(service.document.source?.sheet.sessionId).toBe("read-again"));
    expect(getYaw(service, "bread")).toBe(40);
    expect(service.document.canSave).toBe(true);

    const open: EquipmentSpriteOpen = mockEquipmentSpriteOpen({ isDltx: true });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ open, sprites: [BREAD] }), "another");
    expect(service.document.unsavedCount).toBe(0);
    expect(service.document.history.undoLabel).toBeNull();
  });

  it("drops the steps over an item changed outside, keeping its edit as the files' word changes under it", async () => {
    const { configs, editor, service } = mockServices();

    await read(service, "bread");
    turn(service, "bread", 40);
    configs.set("bread", {
      ...(service.document.source?.items.get("bread")?.configured as IconRenderConfig),
      visual: "x",
    });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD] }), "committed-elsewhere");
    await waitFor(() => expect(service.document.source?.items.get("bread")?.configured.visual).toBe("x"));

    expect(getYaw(service, "bread")).toBe(40);
    expect(service.document.history.undoLabel).toBeNull();
  });

  it("offers to save while the items of a sheet read again fail to read, the save answering them", async () => {
    const { configs, editor, service } = mockServices();

    await read(service, "bread", "bread_old");
    turn(service, "bread", 40);
    mockIpcCommands({
      ...mockItemCommands(configs, VISUAL, FOLLOWS),
      [ESpriteEquipmentCommand.READ_ITEMS]: () => {
        throw new Error("the configs do not resolve");
      },
    });

    mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ sprites: [BREAD, OLD_BREAD] }), "read-again");
    await waitFor(() => expect(service.reading.error?.message).toContain("do not resolve"));

    expect(service.document.canSave).toBe(true);
    expect(await service.document.save()).toBe(true);
    expect(service.document.source?.sheet.sessionId).toBe("read-again");
    expect(service.document.source?.items.get("bread_old")?.configured.view.yaw).toBe(40);
    expect(service.reading.isLoading).toBe(false);
  });

  it("offers to change and save nothing of configs patched by DLTX files", async () => {
    const { service } = mockServices(mockEquipmentSpriteOpen({ isDltx: true }));

    await read(service, "bread");
    turn(service, "bread", 40);

    expect(service.canEdit).toBe(false);
    expect(service.document.canSave).toBe(false);
    expect(listSaves()).toHaveLength(0);
  });
});
