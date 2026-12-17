import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import {
  EEquipmentSheetSource,
  EquipmentSheetLocation,
  EquipmentSpriteMetadata,
  EquipmentSpriteOpen,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import {
  EEquipmentItemKind,
  EEquipmentSlotClaim,
  EquipmentSprite,
  EquipmentSpritePackResult,
} from "@xrf/ipc/types/xrf-sprite";
import { Nullable } from "@xrf/types";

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
    kind: EEquipmentItemKind.OTHER,
    visual: null,
    addons: null,
    customIcon: null,
    origin: null,
    x: 0,
    y: 0,
    w: 1,
    h: 1,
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
