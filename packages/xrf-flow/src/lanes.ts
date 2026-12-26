import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { swallowCancellation } from "#/cancellation";
import { TCancellablePromise } from "#/types";

/**
 * Run in flight on each lane, per instance.
 */
const RUNNING: WeakMap<object, Map<PropertyKey, TCancellablePromise<any>>> = new WeakMap();

/**
 * Starts a flow on a lane, cancelling the one already running there.
 *
 * @param instance - Instance owning the lane.
 * @param slot - Lane shared by the participating methods.
 * @param start - Starts the work, called after the previous flow is cancelled.
 * @returns The new flow's result, or undefined when it is cancelled.
 */
export function runLatestFlow<T>(
  instance: object,
  slot: PropertyKey,
  start: () => TCancellablePromise<T>
): Promise<T | void> {
  cancelLane(instance, slot);

  return trackFlow(instance, slot, start());
}

/**
 * Joins the flow running on a lane, or starts one when the lane is free.
 *
 * @param instance - Instance owning the lane.
 * @param slot - Lane shared by the participating methods.
 * @param start - Starts the work, called only when the lane is free.
 * @returns The running or new flow's result, or undefined when it is cancelled.
 */
export function runLeadingFlow<T>(
  instance: object,
  slot: PropertyKey,
  start: () => TCancellablePromise<T>
): Promise<T | void> {
  const running: Nullable<TCancellablePromise<T>> = RUNNING.get(instance)?.get(slot) ?? null;

  if (running) {
    return running.catch(swallowCancellation);
  }

  return trackFlow(instance, slot, start());
}

/**
 * Cancels the flow running on one lane of an instance.
 *
 * @param instance - Instance owning the run.
 * @param lane - Member that names the lane: the field the run publishes to, or the decorated method.
 */
export function cancelFlow<T extends object>(instance: T, lane: keyof T): void {
  Logger.info("Cancel flow:", lane);
  cancelLane(instance, lane as PropertyKey);
}

/**
 * Cancels every flow running on an instance.
 *
 * @param instance - Instance whose runs are cancelled.
 */
export function cancelFlows(instance: object): void {
  const slots = RUNNING.get(instance);

  if (!slots) {
    return;
  }

  for (const [lane, running] of slots.entries()) {
    Logger.info("Cancel flow:", lane);
    running.cancel();
  }

  slots.clear();
}

/**
 * Tracks a flow on its lane until it settles.
 *
 * @param instance - Instance owning the flow.
 * @param lane - Lane shared by the participating methods.
 * @param promise - Flow to track.
 * @returns The flow's result, or undefined when it is cancelled.
 */
function trackFlow<T>(instance: object, lane: PropertyKey, promise: TCancellablePromise<T>): Promise<T | void> {
  const slots: Map<PropertyKey, TCancellablePromise<any>> = RUNNING.get(instance) ?? new Map();

  slots.set(lane, promise);
  RUNNING.set(instance, slots);

  function forget(): void {
    if (RUNNING.get(instance)?.get(lane) === promise) {
      RUNNING.get(instance)?.delete(lane);
    }
  }

  return promise.then(
    (result: T) => {
      forget();

      return result;
    },
    (error: unknown) => {
      forget();

      return swallowCancellation(error);
    }
  );
}

/**
 * Cancels and forgets the flow running on a lane, if any.
 *
 * @param instance - Instance owning the run.
 * @param lane - Lane to cancel.
 */
function cancelLane(instance: object, lane: PropertyKey): void {
  const running: Nullable<TCancellablePromise<any>> = RUNNING.get(instance)?.get(lane) ?? null;

  running?.cancel();
  RUNNING.get(instance)?.delete(lane);
}
