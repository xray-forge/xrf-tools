import { formatCount, formatNumber } from "@xrf/format";
import { ArchiveDetailEntry, ArchiveDetailLibraryDescription } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Side of one grid slot in metres, `DETAIL_SLOT_SIZE`, fixed by the format.
 */
export const DETAIL_SLOT_METERS: number = 2;

/**
 * Describes the number of planted slots in a detail layer.
 *
 * @param description - Layer to describe.
 * @returns Planted slots and their share of the grid.
 */
export function describePlanting(description: ArchiveDetailLibraryDescription): string {
  if (!description.slots) {
    return "No slots at all";
  }

  const share: string = formatNumber((description.plantedSlots / description.slots) * 100, 1);

  return `${formatCount(description.plantedSlots)} slots · ${share}%`;
}

/**
 * Describes the ground a detail grid covers.
 *
 * @param description - Layer to describe.
 * @returns Extents along X and Z in metres.
 */
export function describeCoverage(description: ArchiveDetailLibraryDescription): string {
  const x: string = formatNumber(description.coversX, 1);
  const z: string = formatNumber(description.coversZ, 1);

  return `Covering ${x} × ${z} m of ground`;
}

/**
 * Describes the number of slot corners that plant one object of the library.
 *
 * A slot plants up to four objects, so the counts of a library sum to more than its planted slots.
 *
 * @param entry - Entry to describe.
 * @returns Corner count, or a phrase for an object that is never planted.
 */
export function describeEntryPlanting(entry: ArchiveDetailEntry): string {
  return entry.plantedCorners
    ? `${formatCount(entry.plantedCorners)} ${entry.plantedCorners === 1 ? "corner" : "corners"}`
    : "Never planted";
}
