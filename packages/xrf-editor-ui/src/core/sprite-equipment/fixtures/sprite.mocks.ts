import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import {
  EEquipmentSheetSource,
  EquipmentDraftEntry,
  EquipmentSheetDraftMetadata,
  EquipmentSheetLocation,
  EquipmentSpriteMetadata,
  EquipmentSpriteOpen,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Rect } from "@xrf/ipc/types/xrf-math";
import {
  EEquipmentSlotClaim,
  EquipmentSheetPicture,
  EquipmentSprite,
  EquipmentSpritePackResult,
} from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

/**
 * A rectangle of one unit at the origin.
 *
 * @param overrides - What this case varies.
 * @returns The rectangle.
 */
export function mockRect(overrides: Partial<Rect<number>> = {}): Rect<number> {
  return { x: 0, y: 0, width: 1, height: 1, ...overrides };
}

/**
 * One section occupying a slot, measured in grid cells.
 *
 * Probable by default, because that is what every shipped tree answers: no gamedata in the workspace declares
 * `$inventory_icon` at all, so a fixture defaulting to declared would be the unrepresentative case.
 *
 * @param section - Section owning the slot.
 * @param overrides - What this case varies; a one-cell slot at the origin otherwise.
 * @returns The sprite as the backend would report it.
 */
export function mockEquipmentSprite(
  section: string,
  overrides: Partial<Omit<EquipmentSprite, "section">> = {}
): EquipmentSprite {
  return {
    section,
    claim: EEquipmentSlotClaim.PROBABLE,
    customIcon: null,
    origin: null,
    cells: mockRect(),
    ...overrides,
  };
}

/**
 * An open naming loose files, which is the only shape a repack can act on.
 *
 * @param overrides - What this case varies.
 * @returns The request as the form would build it.
 */
export function mockEquipmentSpriteOpen(overrides: Partial<EquipmentSpriteOpen> = {}): EquipmentSpriteOpen {
  return {
    roots: { asset: null, roots: [] },
    sheet: { kind: EEquipmentSheetSource.FILE, path: "C:\\game\\equipment.dds" },
    config: { kind: EAssetSource.FILE, path: "C:\\game\\system.ltx" },
    isDltx: false,
    ...overrides,
  };
}

/**
 * Where the sheet an open names turned out to be.
 *
 * @param open - The open whose sheet this locates.
 * @returns The location as the backend would report it.
 */
export function mockEquipmentSheetLocation(open: EquipmentSpriteOpen): EquipmentSheetLocation {
  const path: Nullable<string> = open.sheet.kind === EEquipmentSheetSource.FILE ? open.sheet.path : null;

  return { asset: null, path, writeTarget: path };
}

/**
 * What the backend answers for one opened sheet.
 *
 * @param overrides - What this case varies.
 * @returns The metadata as it crosses IPC.
 */
export function mockEquipmentSpriteMetadata(overrides: Partial<EquipmentSpriteMetadata> = {}): EquipmentSpriteMetadata {
  const open: EquipmentSpriteOpen = overrides.open ?? mockEquipmentSpriteOpen();

  return {
    open,
    location: mockEquipmentSheetLocation(open),
    configError: null,
    sprites: [],
    cellSize: VANILLA_ICON_CELL_SIZE,
    size: { columns: 20, rows: 20 },
    canCompose: true,
    ...overrides,
  };
}

/**
 * What a pack run answers: a finished sheet, unless the case varies it.
 *
 * @param overrides - What this case varies.
 * @returns The result as it crosses IPC.
 */
export function mockEquipmentSpritePackResult(
  overrides: Partial<EquipmentSpritePackResult> = {}
): EquipmentSpritePackResult {
  return {
    outcome: EJobOutcome.COMPLETED,
    duration: 1000,
    savedAt: "C:\\out\\equipment.dds",
    savedWidth: 1024,
    savedHeight: 512,
    packedCount: 12,
    skippedCount: 2,
    ...overrides,
  };
}

/**
 * What became of one slot of a sheet made anew: drawn from its item's model, unless the case varies it.
 *
 * @param section - The item in the slot, and the one it shows.
 * @param overrides - What this case varies.
 * @returns The slot as it crosses IPC.
 */
export function mockEquipmentSheetPicture(
  section: string,
  overrides: Partial<EquipmentSheetPicture> = {}
): EquipmentSheetPicture {
  return {
    cells: mockRect(),
    content: { isPicked: false, kind: "shown", section, source: "model", unlike: [] },
    sections: [section],
    ...overrides,
  };
}

/**
 * One slot of a sheet made anew, its image asked for by the name of its item unless the case varies it.
 *
 * @param section - The item in the slot, and the one it shows.
 * @param overrides - What this case varies of what it shows.
 * @param imageId - What to ask its image by.
 * @returns The slot as it crosses IPC.
 */
export function mockEquipmentDraftEntry(
  section: string,
  overrides: Partial<EquipmentSheetPicture> = {},
  imageId: string = section
): EquipmentDraftEntry {
  return { imageId, picture: mockEquipmentSheetPicture(section, overrides) };
}

/**
 * A sheet made anew, as fine as the one it was made for.
 *
 * @param sheetId - The open sheet it was made for.
 * @param overrides - What this case varies.
 * @returns The draft as it crosses IPC.
 */
export function mockEquipmentSheetDraft(
  sheetId: string,
  overrides: Partial<EquipmentSheetDraftMetadata> = {}
): EquipmentSheetDraftMetadata {
  return {
    cellSize: VANILLA_ICON_CELL_SIZE,
    density: VANILLA_ICON_CELL_SIZE,
    edits: { picks: [], places: [], size: null },
    height: 500,
    entries: [],
    groundId: "ground",
    sheetId,
    width: 1000,
    ...overrides,
  };
}
