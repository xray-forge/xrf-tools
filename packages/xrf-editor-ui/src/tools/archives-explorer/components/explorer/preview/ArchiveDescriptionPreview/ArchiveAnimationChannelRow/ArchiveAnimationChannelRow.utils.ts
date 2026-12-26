import { formatNumber } from "@xrf/format";
import {
  ArchiveAnimationBehavior,
  ArchiveAnimationChannel,
  EArchiveAnimationBehavior,
} from "@xrf/ipc/types/xrf-editor-archives";
import { assertExhaustive, Nullable } from "@xrf/types";

/**
 * Describes the behaviour of a channel outside its keys.
 *
 * @param behavior - Behaviour declared at one end of the envelope.
 * @returns Lower-case phrase, with the stored number for a behaviour the engine does not name.
 */
export function describeBehavior(behavior: ArchiveAnimationBehavior): string {
  switch (behavior.kind) {
    case EArchiveAnimationBehavior.RESET:
      return "reset";
    case EArchiveAnimationBehavior.CONSTANT:
      return "hold";
    case EArchiveAnimationBehavior.REPEAT:
      return "repeat";
    case EArchiveAnimationBehavior.OSCILLATE:
      return "oscillate";
    case EArchiveAnimationBehavior.OFFSET:
      return "offset";
    case EArchiveAnimationBehavior.LINEAR:
      return "linear";
    case EArchiveAnimationBehavior.UNNAMED:
      return `behavior ${behavior.value}`;
    default:
      return assertExhaustive(behavior);
  }
}

/**
 * Returns whether a channel does anything but hold its value outside its keys. No shipped file declares that.
 *
 * @param channel - Channel to check.
 * @returns Whether either end differs from the constant hold.
 */
export function hasDecidedBehavior(channel: ArchiveAnimationChannel): boolean {
  return (
    channel.behaviorBefore.kind !== EArchiveAnimationBehavior.CONSTANT ||
    channel.behaviorAfter.kind !== EArchiveAnimationBehavior.CONSTANT
  );
}

/**
 * Describes the number of keys in a channel and the time they span.
 *
 * @param channel - Channel to describe.
 * @returns Phrase for the channel's value column.
 */
export function describeChannelKeys(channel: ArchiveAnimationChannel): string {
  if (!channel.keys) {
    return "No keys";
  }

  const keys: string = `${channel.keys} ${channel.keys === 1 ? "key" : "keys"}`;
  const from: string = formatNumber(channel.firstSeconds, 2);
  const to: string = formatNumber(channel.lastSeconds, 2);

  return channel.keys === 1 ? `${keys} at ${from} s` : `${keys}, ${from}–${to} s`;
}

/**
 * Describes the value range of a channel, its curve shapes and its behaviour outside the keys.
 *
 * @param channel - Channel to describe.
 * @returns Phrases in reading order, or null for a channel without keys that holds at both ends.
 */
export function describeChannelDetail(channel: ArchiveAnimationChannel): Nullable<string> {
  const detail: Array<string> = [];

  if (channel.keys) {
    detail.push(
      `${formatNumber(channel.minimum, 3)} to ${formatNumber(channel.maximum, 3)}`,
      channel.shapes.join(", ")
    );
  }

  // Every shipped file declares the constant hold, so only another behaviour is shown.
  if (hasDecidedBehavior(channel)) {
    detail.push(`${describeBehavior(channel.behaviorBefore)} before, ${describeBehavior(channel.behaviorAfter)} after`);
  }

  return detail.length ? detail.join(" · ") : null;
}
