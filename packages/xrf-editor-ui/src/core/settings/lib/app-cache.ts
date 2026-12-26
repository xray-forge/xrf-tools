import { systemCommands } from "@xrf/ipc/commands/system";
import { AppCacheEviction, AppCachePolicy, DEFAULT_APP_CACHE_POLICY } from "@xrf/ipc/types/xrf-cache";
import { Logger } from "@xrf/logging";
import { isRecord } from "@xrf/types";

import { APP_CACHE_POLICY_STORAGE_KEY, IStoredValueCodec, jsonCodec, StoredValue } from "@/core/storage";

/**
 * Gibibyte in bytes, the unit of the size limit.
 */
export const GIBIBYTE: number = 1024 ** 3;

/**
 * Allowed range and step of each cache limit: the size in bytes and the unused time in days.
 */
export const APP_CACHE_POLICY_LIMITS = {
  sizeLimit: { max: 50 * GIBIBYTE, min: GIBIBYTE, step: GIBIBYTE },
  unusedDays: { max: 90, min: 1, step: 1 },
} as const;

/**
 * Reads stored cache limits, clamped to their ranges, with the default for a missing or invalid one.
 */
function toAppCachePolicy(stored: unknown): AppCachePolicy {
  const record: Record<string, unknown> = isRecord(stored) ? stored : {};

  function read(key: keyof AppCachePolicy): number {
    const value: unknown = record[key];
    const { max, min } = APP_CACHE_POLICY_LIMITS[key];

    return typeof value === "number" && Number.isFinite(value)
      ? Math.min(max, Math.max(min, Math.round(value)))
      : DEFAULT_APP_CACHE_POLICY[key];
  }

  return { sizeLimit: read("sizeLimit"), unusedDays: read("unusedDays") };
}

/**
 * Storage codec of the cache limits, as JSON.
 */
export const APP_CACHE_POLICY_CODEC: IStoredValueCodec<AppCachePolicy> = jsonCodec(toAppCachePolicy);

/**
 * Prunes the application's caches by the stored limits: files unused for too long, then the least recently used ones
 * over the size limit.
 *
 * The backend skips the run while another instance holds the caches.
 *
 * @param isForced - Whether to prune even if the last run was less than a day ago.
 * @returns Result of the run.
 */
export async function pruneAppCache(isForced: boolean): Promise<AppCacheEviction> {
  const policy: AppCachePolicy = new StoredValue(APP_CACHE_POLICY_STORAGE_KEY, APP_CACHE_POLICY_CODEC).value;

  return systemCommands.pruneAppCache(policy, isForced);
}

/**
 * Prunes the caches at page start, at most once a day; a failure is only logged.
 */
export function pruneAppCacheOnStart(): void {
  pruneAppCache(false).catch((error: unknown) => Logger.warn("Failed to prune the application's caches:", error));
}
