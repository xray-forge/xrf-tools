import { Nullable } from "@xrf/types";
import { useEffect } from "react";

import { PolledCommand } from "@/core/operations/lib/polled-command";

/**
 * Watches a polled command while the caller is mounted.
 *
 * @returns Latest reading, or null before the first; the caller must be an observer.
 */
export function usePolledCommand<T>(polled: PolledCommand<T>): Nullable<T> {
  useEffect(() => polled.watch(), [polled]);

  return polled.value;
}
