import { EEquipmentSheetSource, EquipmentSheetSource } from "@xrf/ipc/types/xrf-editor-sprite-equipment";

/**
 * Describes a sheet for a message about it.
 *
 * @param sheet - Source of the sheet.
 * @returns Its path, or the engine reference it was looked up by.
 */
export function describeEquipmentSheet(sheet: EquipmentSheetSource): string {
  return sheet.kind === EEquipmentSheetSource.FILE ? sheet.path : sheet.reference;
}
