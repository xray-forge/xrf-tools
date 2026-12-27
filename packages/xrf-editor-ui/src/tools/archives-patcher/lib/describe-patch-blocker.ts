import { Nullable } from "@xrf/types";

/**
 * State of the patcher that decides whether a comparison or a patch can start.
 */
export interface IPatchReadiness {
  isBusy: boolean;
  input: Nullable<string>;
  destination: Nullable<string>;
  /** Whether the patch is built from a directory of its own, which `target` then names. */
  isDeliveringOwnTree: boolean;
  target: Nullable<string>;
  /** Base name of the volumes. */
  name: string;
  /** Error of the typed volume size, or null when it is valid. */
  volumeSizeError: Nullable<string>;
}

/**
 * Describes what stops a comparison or a patch from starting.
 *
 * @param state - State of the patcher.
 * @returns The first reason that applies, or null when a run can start.
 */
export function describePatchBlocker(state: IPatchReadiness): Nullable<string> {
  if (state.isBusy) {
    return "Wait for the current operation to finish";
  }

  if (state.input === null || state.destination === null) {
    return "Choose a game and an output first";
  }

  if (state.isDeliveringOwnTree && !state.target) {
    return "Choose the tree the patch delivers first";
  }

  if (!state.name.trim()) {
    return "Enter a volume name";
  }

  return state.volumeSizeError && `Volume size: ${state.volumeSizeError}`;
}
