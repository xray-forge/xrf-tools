import { formatHex, formatNumber } from "@xrf/format";
import {
  ArchiveBounds,
  ArchiveDescribeScope,
  ArchiveReference,
  EArchiveDescribeScope,
  EArchiveReferenceStatus,
} from "@xrf/ipc/types/xrf-editor-archives";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Text for a value the file does not declare, as opposed to one declared at its default.
 */
export const NOT_DECLARED: string = "Not declared";

/**
 * Text for a part of a level without anything to measure, instead of a zero size.
 */
export const NOTHING_TO_MEASURE: string = "Nothing to measure";

/**
 * Describes the result of looking up a reference, in the terms of the open subject.
 *
 * @param reference - Resolved reference.
 * @param scope - Volumes or world that the lookup searched.
 * @returns Path the reference resolved to, or null when it has none; otherwise the reason it did not resolve.
 */
export function describeReferenceStatus(reference: ArchiveReference, scope: ArchiveDescribeScope): Nullable<string> {
  switch (reference.status) {
    case EArchiveReferenceStatus.PRESENT:
      return reference.path ?? null;
    case EArchiveReferenceStatus.ABSENT:
      return scope.kind === EArchiveDescribeScope.WORLD
        ? "Not found in the mounted tree"
        : `Not in ${scope.volumes === 1 ? "this volume" : `these ${scope.volumes} volumes`}`;
    case EArchiveReferenceStatus.UNKNOWN:
      return "Not a name that can be looked up";
    default:
      return assertExhaustive(reference.status);
  }
}

/**
 * Formats a texture colour as the hexadecimal word the descriptor stores.
 *
 * @param value - Colour word from the descriptor.
 * @returns Word as eight hex digits.
 */
export function formatColorWord(value: number): string {
  return formatHex(value, 8);
}

/**
 * Formats a chunk id as `ETextureParams.h` spells it.
 *
 * @param id - Chunk id.
 * @returns Id as four hex digits.
 */
export function formatChunkId(id: number): string {
  return formatHex(id, 4);
}

/**
 * Formats the extents of a part of a level.
 *
 * @param bounds - Extents in metres, or null for a part without anything to measure.
 * @returns Width, height and depth in metres, or {@link NOTHING_TO_MEASURE}.
 */
export function formatLevelBounds(bounds: Nullable<ArchiveBounds>): string {
  if (!bounds) {
    return NOTHING_TO_MEASURE;
  }

  const width: string = formatNumber(bounds.width, 1);
  const height: string = formatNumber(bounds.height, 1);
  const depth: string = formatNumber(bounds.depth, 1);

  return `${width} × ${height} × ${depth} m`;
}
