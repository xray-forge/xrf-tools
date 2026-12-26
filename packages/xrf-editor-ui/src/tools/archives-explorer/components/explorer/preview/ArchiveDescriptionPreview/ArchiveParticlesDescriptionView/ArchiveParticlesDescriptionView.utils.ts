import { formatSeconds } from "@xrf/format";
import {
  ArchiveParticlesEffect,
  ArchiveParticlesEffectName,
  ArchiveParticlesGroupEffect,
} from "@xrf/ipc/types/xrf-editor-archives";

/**
 * Describes the size of an effect.
 *
 * @param effect - Effect to describe.
 * @returns Maximum particle count and number of actions.
 */
export function describeEffectCounts(effect: ArchiveParticlesEffect): string {
  return `${effect.maxParticles} particles · ${effect.actionsCount} ${effect.actionsCount === 1 ? "action" : "actions"}`;
}

/**
 * Describes the time limit and the actions of an effect.
 *
 * Only the kinds of the actions are listed, not their operands, which can run to dozens of domains and envelopes.
 *
 * @param effect - Effect to describe.
 * @returns Phrases in reading order; empty for an effect with neither.
 */
export function describeEffectDetail(effect: ArchiveParticlesEffect): string {
  const detail: Array<string> = [];

  if (effect.timeLimit !== null) {
    detail.push(`stops after ${formatSeconds(effect.timeLimit)}`);
  }

  if (effect.actions.length) {
    detail.push(effect.actions.join(" "));
  }

  return detail.join(" · ");
}

/**
 * Describes an effect that a group names.
 *
 * @param named - Effect name in the group.
 * @returns Name, marked when this library does not define the effect.
 */
export function describeGroupEffectName(named: ArchiveParticlesEffectName): string {
  return named.isDefined ? named.name : `${named.name} (not defined here)`;
}

/**
 * Describes the effects that one slot of a group starts beside its own.
 *
 * @param slot - Slot of the group.
 * @returns One phrase per named effect, in the order birth, play, death.
 */
export function describeGroupEffectChildren(slot: ArchiveParticlesGroupEffect): Array<string> {
  return (
    [
      ["on birth", slot.onBirth],
      ["while playing", slot.onPlay],
      ["on death", slot.onDead],
    ] as const
  )
    .filter(([, named]) => named !== null)
    .map(([role, named]) => `${role} ${describeGroupEffectName(named as ArchiveParticlesEffectName)}`);
}
