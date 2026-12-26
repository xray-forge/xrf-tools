import { formatHex, formatNumber, formatSeconds } from "@xrf/format";
import {
  ArchiveOmfMark,
  ArchiveOmfMarkInterval,
  ArchiveOmfMotion,
  ArchiveOmfQuantized,
  ArchiveOmfTarget,
  EArchiveOmfTarget,
} from "@xrf/ipc/types/xrf-editor-archives";
import { assertExhaustive, Nullable } from "@xrf/types";

import { MOTION_DEFAULT_SPEED } from "@/core/visuals/lib/visual-motion";

/**
 * Decimals of a mark's interval in seconds, the same as `formatSeconds` gives the durations beside it.
 */
const SECOND_DIGITS: number = 2;

/**
 * Decimals of a playback value.
 */
const VALUE_DIGITS: number = 2;

/**
 * Formats a playback value that the engine quantizes.
 *
 * @param quantized - Declared value and the one the engine reads.
 * @returns Engine's value, followed by the declared one when it was clamped.
 */
export function formatQuantized(quantized: ArchiveOmfQuantized): string {
  const value: string = formatNumber(quantized.value, VALUE_DIGITS);

  return quantized.isClamped ? `${value} (declared ${formatNumber(quantized.declared, VALUE_DIGITS)})` : value;
}

/**
 * Describes the length of a motion's frames. See {@link describeMotionDetail} for its playing time.
 *
 * @param motion - Motion to describe.
 * @returns Frame count and duration at the sampling rate.
 */
export function describeMotionLength(motion: ArchiveOmfMotion): string {
  return `${motion.frames} frames · ${formatSeconds(motion.durationSeconds)}`;
}

/**
 * Describes the part or bone a motion plays on.
 *
 * @param target - Target the motion declares.
 * @returns Name or index of the target, or null when none is named, as for 70% of vanilla's cycles.
 */
export function describeMotionTarget(target: ArchiveOmfTarget): Nullable<string> {
  switch (target.kind) {
    case EArchiveOmfTarget.PART:
      return target.name ? `part ${target.name}` : `part ${target.index}, which the partition does not declare`;
    case EArchiveOmfTarget.BONE:
      return target.name ? `bone ${target.name}` : `bone ${target.index}`;
    case EArchiveOmfTarget.UNNAMED:
      return null;
    default:
      return assertExhaustive(target);
  }
}

/**
 * Describes one mark of a motion.
 *
 * @param mark - Mark to describe.
 * @returns Name with its intervals in seconds, or a phrase for a mark without any.
 */
export function describeMotionMark(mark: ArchiveOmfMark): string {
  if (!mark.intervals.length) {
    return `${mark.name}, no interval`;
  }

  const intervals: string = mark.intervals
    .map(
      (interval: ArchiveOmfMarkInterval) =>
        `${formatNumber(interval.from, SECOND_DIGITS)}–${formatNumber(interval.to, SECOND_DIGITS)}`
    )
    .join(", ");

  return `${mark.name} ${intervals}`;
}

/**
 * Describes the target, the blend, the flags and the marks of a motion.
 *
 * @param motion - Motion to describe.
 * @returns Phrases in reading order.
 */
export function describeMotionDetail(motion: ArchiveOmfMotion): Array<string> {
  const detail: Array<string> = [];
  const target: Nullable<string> = describeMotionTarget(motion.target);

  if (target) {
    detail.push(target);
  }

  // Only a changed speed is shown. It explains a playing time that differs from the length of the frames.
  if (motion.speed.declared !== MOTION_DEFAULT_SPEED) {
    detail.push(`plays in ${formatSeconds(motion.playbackSeconds)} at speed ${formatQuantized(motion.speed)}`);
  }

  detail.push(
    `blend ${formatNumber(motion.blend.accrue, VALUE_DIGITS)} in, ${formatNumber(motion.blend.falloff, VALUE_DIGITS)} out`
  );

  if (motion.flags.length) {
    detail.push(motion.flags.join(" "));
  }

  if (motion.unnamedFlags) {
    detail.push(`unnamed bits ${formatHex(motion.unnamedFlags)}`);
  }

  for (const mark of motion.marks) {
    detail.push(describeMotionMark(mark));
  }

  if (motion.hasDivergingLabel) {
    detail.push("the payload still carries another name");
  }

  return detail;
}
