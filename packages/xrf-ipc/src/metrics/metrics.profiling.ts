/**
 * Listener called when payload weighing is turned on or off.
 */
export type IpcProfilingListener = (isEnabled: boolean) => void;

/**
 * Whether payloads are weighed; off until the application restores the saved choice, before its first call.
 */
let isProfiling: boolean = false;

const listeners: Set<IpcProfilingListener> = new Set();

/**
 * Returns whether payloads are weighed.
 */
export function isIpcProfilingEnabled(): boolean {
  return isProfiling;
}

/**
 * Turns payload weighing on or off for later calls, and notifies the listeners of a change.
 */
export function setIpcProfilingEnabled(isEnabled: boolean): void {
  if (isProfiling === isEnabled) {
    return;
  }

  isProfiling = isEnabled;

  for (const listener of listeners) {
    listener(isEnabled);
  }
}

/**
 * Subscribes to changes of payload weighing.
 *
 * @param listener - Called with the new state after each change.
 * @returns Function that removes the listener.
 */
export function subscribeToIpcProfiling(listener: IpcProfilingListener): () => void {
  listeners.add(listener);

  return () => {
    listeners.delete(listener);
  };
}
