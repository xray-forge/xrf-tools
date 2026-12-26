import { Nullable } from "@xrf/types";
import { useCallback, useMemo, useState } from "react";

import { TCommandCompletion } from "@/core/operations/lib/command-reporter";

import { isReplaceError } from "./replace-error";

/**
 * Start of a run that refuses to replace existing files unless forced.
 */
export interface IReplaceRetryStart<T> {
  request: T;
  /** Whether the run may replace files, set only once the user agreed. */
  isForced: boolean;
}

/**
 * Run started unforced, held while the user decides whether to replace existing files.
 */
export interface IReplaceRetry<T> {
  /** Refusal of the held run, or null when none is held. */
  refusal: Nullable<string>;
  /** Runs the request unforced, holding it when it is refused only over existing files. */
  run: (request: T) => Promise<void>;
  /** Runs the held request again, forced. */
  replace: () => Promise<void>;
  /** Drops the held request without replacing anything. */
  dismiss: () => void;
}

/**
 * Runs a request unforced and holds it for confirmation when it would replace existing files.
 *
 * @param start - Starts the run, answering how it ended, or null when it did not start.
 * @returns The run's actions and the refusal to ask about.
 */
export function useReplaceRetry<T>(
  start: (run: IReplaceRetryStart<T>) => Promise<Nullable<TCommandCompletion<unknown>>>
): IReplaceRetry<T> {
  const [held, setHeld] = useState<Nullable<{ request: T; refusal: string }>>(null);

  const run = useCallback(
    async (request: T) => {
      const completion: Nullable<TCommandCompletion<unknown>> = await start({ request, isForced: false });
      const error: Nullable<Error> = completion?.error ?? null;

      if (error !== null && isReplaceError(error)) {
        setHeld({ request, refusal: error.message });
      }
    },
    [start]
  );

  const replace = useCallback(async () => {
    if (held === null) {
      return;
    }

    setHeld(null);

    await start({ request: held.request, isForced: true });
  }, [held, start]);

  const dismiss = useCallback(() => setHeld(null), []);

  const refusal: Nullable<string> = held?.refusal ?? null;

  return useMemo(() => ({ refusal, run, replace, dismiss }), [dismiss, refusal, replace, run]);
}
