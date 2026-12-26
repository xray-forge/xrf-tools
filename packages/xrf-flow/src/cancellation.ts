import { isFlowCancellationError } from "@wirestate/mobx";

/**
 * Returns whether a rejection is a cancelled flow rather than a failure.
 *
 * @param error - Rejection to classify.
 */
export function isCancellation(error: unknown): boolean {
  return isFlowCancellationError(error as Error);
}

/**
 * Ignores the rejection of a cancelled flow and rethrows any other.
 *
 * @param error - Rejection the flow produced.
 */
export function swallowCancellation(error: unknown): void {
  if (!isFlowCancellationError(error as Error)) {
    throw error;
  }
}
