import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useRef, useState } from "react";

/**
 * Default milliseconds between two reports of a dragged value, about every third frame.
 */
export const DEFAULT_DRAFT_INTERVAL: number = 50;

/**
 * Value of a dragged control, and the callbacks that report the drag.
 */
export interface IThrottledValue<T> {
  /** Value to show: the dragged one, or the owner's. */
  value: T;
  /** Whether a dragged value is shown instead of the owner's. */
  isDrafted: boolean;
  /** Records a dragged value, reported to the owner at most once per interval. */
  change: (value: T) => void;
  /**
   * Ends the gesture and reports its last value at once. For a discrete step (`isStep`), a report already pending keeps
   * its interval.
   */
  end: (isStep?: boolean) => void;
}

/**
 * Shows a dragged value at once, but reports it to the owner at most once per interval, always including the last.
 *
 * A value the owner already holds, or was last sent, is not reported. When the owner's value becomes anything other
 * than the last one sent, the drag is dropped, which also ends a gesture the browser cancelled.
 *
 * @param value - Value the owner holds.
 * @param isSame - Returns whether two values are one position of the control; the second is null when none was sent
 *   yet.
 * @param onChange - Called with the new value.
 * @param intervalMs - Least time between two calls, in milliseconds.
 */
export function useThrottledValue<T>(
  value: T,
  isSame: (left: T, right: Nullable<T>) => boolean,
  onChange: (value: T) => void,
  intervalMs: number = DEFAULT_DRAFT_INTERVAL
): IThrottledValue<T> {
  const [draft, setDraft] = useState<Nullable<{ value: T }>>(null);
  const valueRef = useRef<T>(value);
  const onChangeRef = useRef<(value: T) => void>(onChange);
  const isSameRef = useRef<(left: T, right: Nullable<T>) => boolean>(isSame);
  const pending = useRef<Nullable<{ value: T }>>(null);
  const sent = useRef<Nullable<T>>(null);
  const sentAt = useRef<number>(-Infinity);
  const isEnding = useRef<boolean>(false);
  const timer = useRef<Nullable<ReturnType<typeof setTimeout>>>(null);

  valueRef.current = value;
  onChangeRef.current = onChange;
  isSameRef.current = isSame;

  const cancel = useCallback((): void => {
    if (timer.current !== null) {
      clearTimeout(timer.current);
      timer.current = null;
    }
  }, []);

  const flush = useCallback((): void => {
    timer.current = null;

    const next: Nullable<{ value: T }> = pending.current;

    pending.current = null;

    if (
      next !== null &&
      !isSameRef.current(next.value, sent.current) &&
      !isSameRef.current(next.value, valueRef.current)
    ) {
      sent.current = next.value;
      sentAt.current = performance.now();
      onChangeRef.current(next.value);
    }

    if (isEnding.current) {
      isEnding.current = false;
      setDraft(null);
    }
  }, []);

  const change = useCallback(
    (next: T): void => {
      setDraft({ value: next });
      pending.current = { value: next };
      isEnding.current = false;

      if (timer.current !== null) {
        return;
      }

      const wait: number = sentAt.current + intervalMs - performance.now();

      if (wait <= 0) {
        flush();
      } else {
        timer.current = setTimeout(flush, wait);
      }
    },
    [intervalMs, flush]
  );

  const end = useCallback(
    (isStep: boolean = false): void => {
      isEnding.current = true;

      // A discrete step waits for its interval like any change; a release reports at once.
      if (timer.current === null || !isStep) {
        cancel();
        flush();
      }
    },
    [cancel, flush]
  );

  // A value this hook did not send overrides the drag.
  useEffect(() => {
    if (!isSameRef.current(value, sent.current)) {
      cancel();
      pending.current = null;
      sent.current = null;
      isEnding.current = false;
      setDraft(null);
    }
  }, [value, cancel]);

  // A control unmounted mid-drag still reports its last value.
  useEffect(
    () => () => {
      if (timer.current !== null) {
        cancel();
        flush();
      }
    },
    [cancel, flush]
  );

  return { change, end, isDrafted: draft !== null, value: draft === null ? value : draft.value };
}
