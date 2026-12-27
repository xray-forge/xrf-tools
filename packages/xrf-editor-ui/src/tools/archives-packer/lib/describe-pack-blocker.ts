import { Nullable } from "@xrf/types";

/**
 * State of the packer that decides whether a pack can start.
 */
export interface IPackReadiness {
  isBusy: boolean;
  source: Nullable<string>;
  destination: Nullable<string>;
  /** Error of the typed volume size, or null when it is valid. */
  volumeSizeError: Nullable<string>;
}

/**
 * Describes what stops a pack from starting.
 *
 * @param state - State of the packer.
 * @returns The first reason that applies, or null when a pack can start.
 */
export function describePackBlocker(state: IPackReadiness): Nullable<string> {
  if (state.isBusy) {
    return "Wait for the current operation to finish";
  }

  if (!state.source || !state.destination) {
    return "Choose a source and an output first";
  }

  return state.volumeSizeError && `Volume size: ${state.volumeSizeError}`;
}
