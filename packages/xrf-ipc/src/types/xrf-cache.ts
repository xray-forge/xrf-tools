// Auto-generated rust bindings. Do not edit it manually.

/** Default policy: a week unused and five gibibytes in total. */
export const DEFAULT_APP_CACHE_POLICY: AppCachePolicy = { sizeLimit: 5368709120, unusedDays: 7 };

/** Result of a cache prune: whether it ran, and what it removed and kept. */
export type AppCacheEviction = {
  /** Whether the prune ran; it skips when another instance holds the caches or one ran within the day. */
  isDone: boolean;
  removedEntries: number;
  removedBytes: number;
  keptEntries: number;
  keptBytes: number;
};

/** Retention policy of application caches. */
export type AppCachePolicy = {
  /** Days an entry may go unread before it is removed. */
  unusedDays: number;
  /** Total bytes all caches may hold; past it the least recently used entries are removed. */
  sizeLimit: number;
};
