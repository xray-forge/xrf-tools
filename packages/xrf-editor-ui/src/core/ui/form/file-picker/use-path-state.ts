import { isTauri } from "@tauri-apps/api/core";
import { Nullable } from "@xrf/types";
import { useCallback, useRef, useState } from "react";

import { IFileFilter } from "@/core/path/file-filters";
import { askToOpen, askToOpenDirectory, askToSave } from "@/core/path/native-dialog";

export interface IPathStateOptions {
  title?: string;
  filters?: Nullable<Array<IFileFilter>>;
  isDisabled?: boolean;
  isDirectory?: boolean;
  /**
   * Whether the path is a destination, which need not exist yet.
   *
   * It does not choose the kind of path: with `isDirectory` the dialog still picks a directory.
   */
  isSave?: boolean;
  /** Returns the starting path, read once on the first render. */
  initial?: () => Nullable<string>;
}

export type TPathState = [Nullable<string>, (value: Nullable<string>) => void, () => Promise<Nullable<string>>];

/**
 * Keeps a picked path and opens the dialog at it.
 *
 * The action does nothing while disabled or outside the desktop shell. A cancelled dialog keeps the current path.
 *
 * @returns The path, its setter, and the action that picks one and returns it, or null.
 */
export function usePathState({
  title = "Provide path",
  filters = null,
  isDisabled = false,
  isDirectory = false,
  isSave = false,
  initial,
}: IPathStateOptions = {}): TPathState {
  const [pathState, setPathState] = useState<Nullable<string>>(() => initial?.() ?? null);

  // A ref keeps the callback stable while the dialog opens at the latest path.
  const pathRef = useRef<Nullable<string>>(pathState);

  pathRef.current = pathState;

  // Callers declare filters inline, so they are compared by content to keep the callback stable.
  const filtersKey: string = JSON.stringify(filters);

  const onSelectPath = useCallback(async (): Promise<Nullable<string>> => {
    if (isDisabled || !isTauri()) {
      return null;
    }

    const start: Nullable<string> = pathRef.current;

    // `isDirectory` is checked first, because a save dialog cannot pick a directory. `isSave` otherwise only relaxes
    // the existence check in `usePathField`.
    const pathResponse: Nullable<string> = isDirectory
      ? await askToOpenDirectory({ title, start, isDestination: isSave })
      : isSave
        ? await askToSave({ title, start, filters })
        : await askToOpen({ title, start, filters });

    // A cancelled dialog returns null and keeps the previous path.
    if (pathResponse) {
      setPathState(pathResponse);
    }

    // Returned as well as stored, so a caller can persist exactly the picked path.
    return pathResponse;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [title, isDirectory, isDisabled, isSave, filtersKey]);

  return [pathState, setPathState, onSelectPath];
}
