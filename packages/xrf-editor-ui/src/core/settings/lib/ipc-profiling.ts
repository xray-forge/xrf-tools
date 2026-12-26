import { setIpcProfilingEnabled, subscribeToIpcProfiling } from "@xrf/ipc";

import { booleanCodec, IPC_PROFILING_STORAGE_KEY, StoredValue } from "@/core/storage";

/**
 * Restores the stored IPC payload weighing setting and saves each later change.
 *
 * Call it before the first backend call, so the setting also applies to calls made during startup.
 *
 * @returns Stops saving changes, for tests.
 */
export function persistIpcProfiling(): () => void {
  const stored: StoredValue<boolean> = new StoredValue(IPC_PROFILING_STORAGE_KEY, booleanCodec(false));

  setIpcProfilingEnabled(stored.value);

  return subscribeToIpcProfiling(stored.set);
}
