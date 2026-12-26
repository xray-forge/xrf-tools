import { formatNumber } from "@xrf/format";
import { ArchiveAnmDescription } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

/**
 * Largest difference between the last key and the declared end that is not reported, in seconds.
 */
const REACH_TOLERANCE: number = 0.05;

/**
 * Describes a difference between the last key and the end of the declared range.
 *
 * @param description - Animation to describe.
 * @returns Phrase for the difference, or null when the two agree or either is unknown.
 */
export function describeKeyedReach(description: ArchiveAnmDescription): Nullable<string> {
  const { keyedSeconds, durationSeconds } = description;

  if (
    keyedSeconds === null ||
    durationSeconds === null ||
    Math.abs(keyedSeconds - durationSeconds) <= REACH_TOLERANCE
  ) {
    return null;
  }

  const reach: string = formatNumber(keyedSeconds, 2);

  return keyedSeconds > durationSeconds
    ? `Reaching ${reach} s, past the end of the declared range`
    : `Reaching ${reach} s, short of the declared end`;
}
