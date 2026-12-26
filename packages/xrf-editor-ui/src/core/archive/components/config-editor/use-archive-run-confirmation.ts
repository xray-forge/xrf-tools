import { Nullable } from "@xrf/types";
import { Dispatch, SetStateAction, useCallback, useMemo, useState } from "react";

export interface IArchiveRunConfirmation<TRun extends string> {
  /** Run being confirmed, or null while the confirmation is closed. */
  run: Nullable<TRun>;
  /** Whether the user agreed to replace the volumes already in the destination. */
  isForced: boolean;
  setIsForced: Dispatch<SetStateAction<boolean>>;
  /** Opens the confirmation for a run and clears `isForced`. */
  open: (run: TRun) => void;
  close: () => void;
}

/**
 * Holds the confirmation an archive configuration editor shows before a run.
 *
 * Agreeing to replace volumes lasts for one confirmation only.
 */
export function useArchiveRunConfirmation<TRun extends string>(): IArchiveRunConfirmation<TRun> {
  const [run, setRun] = useState<Nullable<TRun>>(null);
  const [isForced, setIsForced] = useState<boolean>(false);

  const open = useCallback((next: TRun) => {
    setIsForced(false);
    setRun(next);
  }, []);

  const close = useCallback(() => setRun(null), []);

  return useMemo(() => ({ run, isForced, setIsForced, open, close }), [run, isForced, open, close]);
}
