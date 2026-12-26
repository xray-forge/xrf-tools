import { useSyncExternalStore } from "react";

/**
 * Number of writes made through the storage helpers.
 */
let revision: number = 0;

/**
 * Listeners called after each write.
 */
const listeners: Set<() => void> = new Set();

/**
 * Records a local storage write and notifies the listeners.
 *
 * Not exported from this directory's index, because only `read-write.ts` writes.
 */
export function bumpLocalStorageRevision(): void {
  revision += 1;

  for (const listener of listeners) {
    listener();
  }
}

/**
 * Returns the number of writes made through the storage helpers.
 */
export function getLocalStorageRevision(): number {
  return revision;
}

/**
 * Watches for writes made through the storage helpers.
 *
 * @param onChange - Called after each write.
 * @returns Stops watching.
 */
export function subscribeToLocalStorage(onChange: () => void): () => void {
  listeners.add(onChange);

  return () => {
    listeners.delete(onChange);
  };
}

/**
 * Re-renders when local storage is written through the storage helpers.
 *
 * The browser's `storage` event does not fire in the window that wrote, and the application has one window. Writes that
 * bypass the helpers, such as MUI's own `theme` key, are missed, so a view that must be exact also reads storage on
 * mount.
 *
 * @returns The current revision, for use as a dependency.
 */
export function useLocalStorageRevision(): number {
  return useSyncExternalStore(subscribeToLocalStorage, getLocalStorageRevision);
}
