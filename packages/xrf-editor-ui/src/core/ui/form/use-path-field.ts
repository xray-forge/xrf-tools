import { Nullable } from "@xrf/types";
import { IPathFieldRecents } from "@xrf/ui/form/file-picker";
import { useCallback, useEffect, useMemo, useState } from "react";

import { IFileFilter } from "@/core/path/file-filters";
import { isPathPresent } from "@/core/path/presence";
import { EToolId } from "@/core/routing/tool";
import {
  getFieldRecentsStorageKey,
  getFieldValueStorageKey,
  getLocalStorageValue,
  setLocalStorageValueSafe,
} from "@/core/storage";
import { usePathState } from "@/core/ui/form/file-picker/use-path-state";
import { IPathRecents, usePathRecents } from "@/core/ui/form/use-path-recents";
import { IPathSeed, TPathSeed, usePathSeed } from "@/core/ui/form/use-path-seed";

const VALIDATE_DEBOUNCE_MS: number = 250;

export interface IPathFieldOptions {
  /** Tool that owns this field. */
  tool: EToolId;
  /** Name of the field, unique only within its tool, for example `source`. */
  id: string;
  title?: string;
  filters?: Nullable<Array<IFileFilter>>;
  isDirectory?: boolean;
  isSave?: boolean;
  isDisabled?: boolean;
  isRequired?: boolean;
  /**
   * Returns a first guess when no path is stored. Only output fields have one.
   */
  seed?: TPathSeed;
}

export interface IPathField {
  value: Nullable<string>;
  error: Nullable<string>;
  isValid: boolean;
  select: () => Promise<void>;
  clear: () => void;
  setValue: (value: Nullable<string>) => void;
  /** Paths this field was given before, with the actions on them. */
  recents: IPathFieldRecents;
  /** Records the current value in the history. */
  commit: () => void;
}

/**
 * Manages a remembered, validated filesystem path for one form field.
 *
 * The stored path is read once, on the first render, and written only by `select`, `clear`, `setValue` and picking a
 * recent path. A guess is never stored. Clearing requests the guess again and keeps the history.
 *
 * The history records a path only when it is picked or committed, never while it is typed.
 *
 * @param options - Field identity, dialog behavior, and validation options.
 * @param options.tool - Tool the field belongs to, which scopes its storage.
 * @param options.id - Field name within that tool.
 * @param options.title - Path dialog title.
 * @param options.filters - File filters of the dialog.
 * @param options.isDirectory - Whether the dialog selects a directory.
 * @param options.isSave - Whether the path may name a new output, which skips the existence check.
 * @param options.isDisabled - Whether selection is disabled.
 * @param options.isRequired - Whether an empty path is invalid; true by default.
 * @param options.seed - Async guess used when no path is stored.
 * @returns The path, its validation result, and the field's actions.
 */
export function usePathField({
  tool,
  id,
  title,
  filters = null,
  isDirectory = false,
  isSave = false,
  isDisabled = false,
  isRequired = true,
  seed,
}: IPathFieldOptions): IPathField {
  const storageKey: string = getFieldValueStorageKey(tool, id);

  const [value, setPath, selectPath] = usePathState({
    title,
    filters,
    isDirectory,
    isSave,
    isDisabled,
    initial: () => getLocalStorageValue(storageKey),
  });

  const [error, setError] = useState<Nullable<string>>(null);

  // A guess fills the field without being stored, so each session guesses again until the user picks a path.
  const { request: requestSeed, supersede: supersedeSeed }: IPathSeed = usePathSeed({ seed, onSeeded: setPath });

  const history: IPathRecents = usePathRecents(getFieldRecentsStorageKey(tool, id));

  const setValue = useCallback(
    (next: Nullable<string>): void => {
      supersedeSeed();
      setPath(next);
      setLocalStorageValueSafe(storageKey, next);
    },
    [setPath, storageKey, supersedeSeed]
  );

  const clear = useCallback((): void => {
    setPath(null);
    setLocalStorageValueSafe(storageKey, null);
    requestSeed();
  }, [requestSeed, setPath, storageKey]);

  const select = useCallback(async (): Promise<void> => {
    // Dropped before the dialog opens, because the picked path is set before this call resumes and a late guess would
    // overwrite it.
    supersedeSeed();

    const picked: Nullable<string> = await selectPath();

    // A cancelled dialog changes nothing, so an empty field requests its guess again.
    if (picked === null) {
      if (value === null) {
        requestSeed();
      }

      return;
    }

    setLocalStorageValueSafe(storageKey, picked);

    history.record(picked);
  }, [history, requestSeed, selectPath, storageKey, supersedeSeed, value]);

  const recents: IPathFieldRecents = useMemo(
    () => ({
      forget: history.forget,
      pick: (path: string): void => {
        setValue(path);
        history.record(path);
      },
      records: history.records,
    }),
    [history, setValue]
  );

  const commit = useCallback((): void => {
    // An empty value or a missing path is not worth offering again. A destination has no error, so it is always
    // recorded.
    if (value && !error) {
      history.record(value);
    }
  }, [error, history, value]);

  // Checked against storage, because a guess is wanted only when nothing was remembered.
  useEffect(() => {
    if (getLocalStorageValue(storageKey) === null) {
      requestSeed();
    }
  }, [requestSeed, storageKey]);

  useEffect(() => {
    if (!value || isSave) {
      setError(null);

      return;
    }

    let isCurrent: boolean = true;

    const handle = setTimeout(() => {
      // A path the host refuses to check cannot be read by any tool either, so it counts as missing.
      isPathPresent(value).then((isPresent) => isCurrent && setError(isPresent ? null : "Path does not exist"));
    }, VALIDATE_DEBOUNCE_MS);

    return () => {
      isCurrent = false;
      clearTimeout(handle);
    };
  }, [value, isSave]);

  return {
    value,
    error,
    isValid: (!isRequired || Boolean(value)) && !error,
    select,
    clear,
    setValue,
    recents,
    commit,
  };
}
