import { formatNumber, formatSeconds } from "@xrf/format";
import { ArchiveLightAnimItem } from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the duration and frame rate of a colour animation.
 *
 * @param item - Animation to describe.
 * @returns Duration, frame count and rate, or a phrase for an animation that never advances.
 */
export function describeTiming(item: ArchiveLightAnimItem): string {
  const rate: string = `${formatNumber(item.fps, 0)} fps`;

  return item.durationSeconds === null
    ? `${item.frames} frames · never advances`
    : `${formatSeconds(item.durationSeconds)} · ${item.frames} frames at ${rate}`;
}
