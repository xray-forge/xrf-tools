import { Nullable } from "@xrf/types";
import { useRef } from "react";

/**
 * Keeps the previous value so a view can show it while the next one loads.
 *
 * @param current - Value of the current selection, null while it loads.
 * @param isStale - Whether to keep the previous value while there is none, normally the loading flag.
 * @returns The current value, or the previous one while the next loads.
 */
export function useKeepPreviousValue<T>(current: Nullable<T>, isStale: boolean): Nullable<T> {
  const last = useRef<Nullable<T>>(null);

  if (current !== null) {
    last.current = current;
  } else if (!isStale) {
    // A selection that loaded nothing is an answer, so the old value must go.
    last.current = null;
  }

  return last.current;
}
