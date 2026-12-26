import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { useEffect, useRef, useState } from "react";

/**
 * Reads a value on an interval while the component is mounted and the document is visible.
 *
 * A hidden document, such as a minimized window, is not polled and is read at once when shown again. A failed read is
 * logged and keeps the last value.
 *
 * @param read - Reads the current value, synchronously or not.
 * @param intervalMs - Milliseconds between reads.
 * @returns The latest value, or null before the first read completes.
 */
export function usePolledValue<T>(read: () => T | Promise<T>, intervalMs: number): Nullable<T> {
  const [value, setValue] = useState<Nullable<T>>(null);
  const readRef = useRef<() => T | Promise<T>>(read);
  const valueRef = useRef<Nullable<T>>(null);

  readRef.current = read;

  useEffect(() => {
    let isMounted: boolean = true;
    let isReading: boolean = false;

    async function poll(): Promise<void> {
      if (isReading || document.visibilityState === "hidden") {
        return;
      }

      isReading = true;

      try {
        const next: T = await readRef.current();

        // React does not always skip the render for an equal value, so it is compared here.
        if (isMounted && !Object.is(next, valueRef.current)) {
          valueRef.current = next;
          setValue(next);
        }
      } catch (error) {
        Logger.warn("Unexpected error during polling:", error);
      } finally {
        isReading = false;
      }
    }

    function onVisibilityChange(): void {
      void poll();
    }

    void poll();

    const timer: ReturnType<typeof setInterval> = setInterval(() => void poll(), intervalMs);

    document.addEventListener("visibilitychange", onVisibilityChange);

    return () => {
      isMounted = false;

      clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisibilityChange);
    };
  }, [intervalMs]);

  return value;
}
