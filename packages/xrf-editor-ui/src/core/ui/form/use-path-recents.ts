import { IPathRecord } from "@xrf/ui/form/file-picker";
import { useCallback, useMemo, useRef, useState } from "react";

import { forgetRecentPath, readRecentPaths, recordRecentPath, writeRecentPaths } from "@/core/ui/form/path-recents";

/**
 * Recent paths of a field and the actions that change them.
 */
export interface IPathRecents {
  /** Remembered paths, newest first. */
  records: ReadonlyArray<IPathRecord>;
  /** Moves or adds a path to the head. */
  record: (path: string) => void;
  /** Removes a path. */
  forget: (path: string) => void;
}

/**
 * Manages the recent paths of a field, read once on the first render.
 *
 * It holds only recorded paths, never the field's current value or a guess.
 *
 * @param storageKey - Storage key of the history.
 * @returns The history and its actions, stable while the list is unchanged.
 */
export function usePathRecents(storageKey: string): IPathRecents {
  const [records, setRecords] = useState<ReadonlyArray<IPathRecord>>(() => readRecentPaths(storageKey));

  const recordsRef = useRef<ReadonlyArray<IPathRecord>>(records);

  const apply = useCallback(
    (next: Array<IPathRecord>): void => {
      recordsRef.current = next;

      setRecords(next);
      writeRecentPaths(storageKey, next);
    },
    [storageKey]
  );

  const record = useCallback(
    (path: string): void => apply(recordRecentPath(recordsRef.current, path, Date.now())),
    [apply]
  );

  const forget = useCallback((path: string): void => apply(forgetRecentPath(recordsRef.current, path)), [apply]);

  // One object, so every layer up to the menu passes the history as a single prop.
  return useMemo(() => ({ forget, record, records }), [forget, record, records]);
}
