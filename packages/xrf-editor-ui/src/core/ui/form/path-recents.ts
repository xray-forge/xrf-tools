import { isSamePath } from "@xrf/path";
import { Nullable } from "@xrf/types";
import { IPathRecord } from "@xrf/ui/form/file-picker";

import { parseLocalStorageValueSafe, setLocalStorageValueSafe } from "@/core/storage";

/**
 * Paths kept per field, the same number the menu shows.
 */
export const RECENT_PATHS_LIMIT: number = 10;

/**
 * Reads a field's history, dropping unusable records and duplicates.
 *
 * @param key - Storage key to read.
 * @returns The stored records, newest first, at most {@link RECENT_PATHS_LIMIT}; none when the content does not parse.
 */
export function readRecentPaths(key: string): Array<IPathRecord> {
  const stored: unknown = parseLocalStorageValueSafe(key);

  if (!Array.isArray(stored)) {
    return [];
  }

  return stored.reduce((records: Array<IPathRecord>, candidate: unknown) => {
    const record: Nullable<IPathRecord> = toRecord(candidate);

    if (record && records.length < RECENT_PATHS_LIMIT && !contains(records, record.path)) {
      records.push(record);
    }

    return records;
  }, []);
}

/**
 * Stores a field's history, logging a failure instead of throwing it.
 *
 * @param key - Storage key to write.
 * @param records - Records to store, newest first; none removes the key.
 */
export function writeRecentPaths(key: string, records: ReadonlyArray<IPathRecord>): void {
  setLocalStorageValueSafe(key, records.length ? JSON.stringify(records) : null);
}

/**
 * Returns the history with a path moved or added to its head.
 *
 * The oldest record is dropped once the list is full, and an empty path changes nothing.
 *
 * @param records - Current history, newest first.
 * @param path - Path that was just used.
 * @param at - Time of use, in epoch milliseconds.
 * @returns The new history, newest first.
 */
export function recordRecentPath(records: ReadonlyArray<IPathRecord>, path: string, at: number): Array<IPathRecord> {
  if (!path) {
    return [...records];
  }

  return [{ at, path }, ...forgetRecentPath(records, path)].slice(0, RECENT_PATHS_LIMIT);
}

/**
 * Returns the history without a path.
 *
 * @param records - Current history.
 * @param path - Path to forget.
 * @returns The new history.
 */
export function forgetRecentPath(records: ReadonlyArray<IPathRecord>, path: string): Array<IPathRecord> {
  return records.filter((it: IPathRecord) => !isSamePath(it.path, path));
}

/**
 * Returns whether the history holds a path, compared with `isSamePath`.
 */
function contains(records: ReadonlyArray<IPathRecord>, path: string): boolean {
  return records.some((it: IPathRecord) => isSamePath(it.path, path));
}

/**
 * Reads a stored element as a record, or returns `null` when it is not one.
 */
function toRecord(candidate: unknown): Nullable<IPathRecord> {
  if (typeof candidate !== "object" || candidate === null) {
    return null;
  }

  const { path, at } = candidate as Partial<IPathRecord>;

  if (typeof path !== "string" || !path || typeof at !== "number" || !Number.isFinite(at)) {
    return null;
  }

  return { at, path };
}
