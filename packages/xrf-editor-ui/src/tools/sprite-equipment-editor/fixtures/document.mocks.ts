import { expect } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { CommandBus, Container } from "@wirestate/core";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { mockInvoke, mockIpcCommands } from "@xrf/ipc/testing";
import { EquipmentSpriteOpen } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { JobsService } from "@/core/jobs/services/jobs.service";
import {
  mockEquipmentSprite,
  mockEquipmentSpriteMetadata,
  mockEquipmentSpriteOpen,
  mockRect,
} from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { mockContainer } from "@/fixtures/utils/container";
import { mockItemCommands, mockShownEquipmentSprite } from "@/tools/sprite-equipment-editor/fixtures/editor.mocks";
import { EquipmentClipboardService } from "@/tools/sprite-equipment-editor/services/equipment-clipboard";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSaveService } from "@/tools/sprite-equipment-editor/services/equipment-save";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { EquipmentSlotService } from "@/tools/sprite-equipment-editor/services/equipment-slot";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

export const RIFLE: EquipmentSprite = mockEquipmentSprite("wpn_ak74", { cells: mockRect({ width: 5, height: 2 }) });
export const BREAD: EquipmentSprite = mockEquipmentSprite("bread", { cells: mockRect({ x: 6 }) });
export const OLD_BREAD: EquipmentSprite = mockEquipmentSprite("bread_old", { cells: mockRect({ x: 7 }) });

/**
 * Model of every item, and the sections an item follows when its own section sets nothing.
 */
export const VISUAL: string = "meshes\\item.ogf";
export const FOLLOWS: Record<string, Array<string>> = { bread_new: ["bread_old", "bread"], bread_old: ["bread"] };

export interface IMockEquipmentServices {
  clipboard: EquipmentClipboardService;
  commandBus: CommandBus;
  /** Render settings of each saved item, by section. */
  configs: Map<string, IconRenderConfig>;
  document: EquipmentDocumentService;
  editor: SpriteEquipmentEditorService;
  grid: EquipmentGridService;
  picture: EquipmentPictureService;
  save: EquipmentSaveService;
  slot: EquipmentSlotService;
}

/**
 * Creates the tool's services over a sheet with a rifle, a bread and an old bread that is drawn like the bread.
 *
 * @param open - Request the sheet was opened with.
 * @returns The services, already following the open sheet, and the configs that keep the saves.
 */
export function mockEquipmentServices(open: EquipmentSpriteOpen = mockEquipmentSpriteOpen()): IMockEquipmentServices {
  const configs: Map<string, IconRenderConfig> = new Map();

  mockIpcCommands(mockItemCommands(configs, VISUAL, FOLLOWS));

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
    EquipmentClipboardService,
    EquipmentIconService,
    EquipmentSlotService,
  ]);
  const editor: SpriteEquipmentEditorService = container.get(SpriteEquipmentEditorService);

  mockShownEquipmentSprite(editor, mockEquipmentSpriteMetadata({ open, sprites: [RIFLE, BREAD, OLD_BREAD] }), "sheet");

  const document: EquipmentDocumentService = container.get(EquipmentDocumentService);
  const grid: EquipmentGridService = container.get(EquipmentGridService);

  document.onProvision();
  grid.onProvision();

  return {
    clipboard: container.get(EquipmentClipboardService),
    commandBus: container.get(CommandBus),
    configs,
    document,
    editor,
    grid,
    picture: container.get(EquipmentPictureService),
    save: container.get(EquipmentSaveService),
    slot: container.get(EquipmentSlotService),
  };
}

/**
 * Looks at each item in turn until it is read.
 */
export async function readItems(document: EquipmentDocumentService, ...sections: Array<string>): Promise<void> {
  for (const section of sections) {
    document.look(section);
    await waitFor(() => expect(document.getRender(section)).not.toBeNull());
  }
}

/**
 * Changes an item's yaw as one step.
 */
export function turnItem(document: EquipmentDocumentService, section: string, yaw: number): void {
  const render: IconRenderConfig = document.getRender(section) as IconRenderConfig;

  document.document.step(`Change yaw of ${section}`, () =>
    document.renders.change({ [section]: { ...render, view: { ...render.view, yaw } } })
  );
}

export function getYaw(document: EquipmentDocumentService, section: string): Nullable<number> {
  return document.getRender(section)?.view.yaw ?? null;
}

/**
 * Lists the requests sent with a command, in order.
 */
export function listRequests<T>(command: ESpriteEquipmentCommand): Array<T> {
  return mockInvoke.mock.calls
    .filter(([asked]) => asked === command)
    .map(([, args]) => (args as { request: T }).request);
}

export function countReads(): number {
  return mockInvoke.mock.calls.filter(([command]) => command === ESpriteEquipmentCommand.READ_ITEMS).length;
}

/**
 * Drags the slot at one cell to another, both as `[row, column]` on 50 pixel cells; with Alt held, only the picked
 * item.
 *
 * @returns The refusal at the target cell, or null.
 */
export function dragSlot(
  grid: EquipmentGridService,
  [row, column]: [number, number],
  [toRow, toColumn]: [number, number],
  isAltHeld: boolean = false
): Nullable<string> {
  const drag = grid.press({ x: column * 50 + 10, y: row * 50 + 10 }, { altKey: isAltHeld });

  drag?.move({ x: toColumn * 50 + 10, y: toRow * 50 + 10 });

  const { refusal } = grid.drag ?? { refusal: null };

  drag?.end({ x: toColumn * 50 + 10, y: toRow * 50 + 10 });

  return refusal;
}
