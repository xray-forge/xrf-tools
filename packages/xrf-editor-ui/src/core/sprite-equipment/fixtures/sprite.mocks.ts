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
 * Creates a rectangle of one unit at the origin.
 *
 * @param overrides - Fields to change.
 * @returns The rectangle.
 */
export function mockRect(overrides: Partial<Rect<number>> = {}): Rect<number> {
  return { x: 0, y: 0, width: 1, height: 1, ...overrides };
}

/**
 * Creates a section's sprite, in one cell at the origin by default.
 *
 * Its claim is probable by default, as in shipped configs, which never declare `$inventory_icon`.
 *
 * @param section - Section that owns the slot.
 * @param overrides - Fields to change.
 * @returns The sprite as the backend reports it.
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
 * Creates an open request that names loose files, the only kind a repack accepts.
 *
 * @param overrides - Fields to change.
 * @returns The request as the form builds it.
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
 * Creates the location of the sheet an open request names.
 *
 * @param open - Request whose sheet to locate.
 * @returns The location as the backend reports it.
 */
export function mockEquipmentSheetLocation(open: EquipmentSpriteOpen): EquipmentSheetLocation {
  const path: Nullable<string> = open.sheet.kind === EEquipmentSheetSource.FILE ? open.sheet.path : null;

  return { asset: null, path, writeTarget: path };
}

/**
 * Creates the metadata of an opened sheet.
 *
 * @param overrides - Fields to change.
 * @returns The metadata as the backend reports it.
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
 * Creates the result of a pack run, completed by default.
 *
 * @param overrides - Fields to change.
 * @returns The result as the backend reports it.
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
    isUpdate: false,
    packedCount: 12,
    skippedCount: 2,
    ...overrides,
  };
}

/**
 * Creates one slot of a regenerated sheet, drawn from its item's model by default.
 *
 * @param section - Item in the slot, which is also the one shown.
 * @param overrides - Fields to change.
 * @returns The slot as the backend reports it.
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
 * Creates a draft entry for one slot of a regenerated sheet.
 *
 * @param section - Item in the slot, which is also the one shown.
 * @param overrides - Fields of the slot to change.
 * @param imageId - Id to request the image by; the section by default.
 * @returns The entry as the backend reports it.
 */
export function mockEquipmentDraftEntry(
  section: string,
  overrides: Partial<EquipmentSheetPicture> = {},
  imageId: string = section
): EquipmentDraftEntry {
  return { imageId, picture: mockEquipmentSheetPicture(section, overrides) };
}

/**
 * Creates a regenerated sheet with vanilla cell size and density.
 *
 * @param sheetId - Open sheet it was made for.
 * @param overrides - Fields to change.
 * @returns The draft as the backend reports it.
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
