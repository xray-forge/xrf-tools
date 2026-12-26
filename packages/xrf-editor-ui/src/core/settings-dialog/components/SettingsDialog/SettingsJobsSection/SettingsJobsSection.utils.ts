import { Nullable } from "@xrf/types";

/**
 * Returns a phase's share of a run.
 *
 * @param duration - Duration of the phase, in milliseconds.
 * @param total - Duration of every sampled phase, in milliseconds.
 * @returns The share in percent, or null when nothing was sampled.
 */
export function toPhaseShare(duration: number, total: number): Nullable<number> {
  return total > 0 ? (duration / total) * 100 : null;
}
