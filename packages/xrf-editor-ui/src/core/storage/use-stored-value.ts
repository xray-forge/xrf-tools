import { useCallback, useState } from "react";

import { setLocalStorageValueSafe } from "@/core/storage/read-write";
import { StoredValue } from "@/core/storage/stored-value";
import { IStoredValueCodec } from "@/core/storage/stored-value-codec";

/**
 * Value with the key it was read under, so a changed key is noticed in the same render.
 */
interface IHeldStoredValue<T> {
  key: string;
  value: T;
}

/**
 * Keeps a stored setting as component state: the hook form of {@link StoredValue}, for a value no service shares.
 *
 * The value is read on the first render and again in the render where the key changes. The setter also stores it.
 *
 * @param key - Storage key from `keys.ts`.
 * @param codec - String format of the value; keep it stable across renders, because the setter depends on it.
 * @returns The value and its setter.
 */
export function useStoredValue<T>(key: string, codec: IStoredValueCodec<T>): [T, (value: T) => void] {
  const [held, setHeld] = useState<IHeldStoredValue<T>>(() => ({ key, value: StoredValue.read(key, codec) }));

  let current: IHeldStoredValue<T> = held;

  if (held.key !== key) {
    current = { key, value: StoredValue.read(key, codec) };
    setHeld(current);
  }

  const set = useCallback(
    (value: T): void => {
      setHeld({ key, value });
      setLocalStorageValueSafe(key, codec.write(value));
    },
    [codec, key]
  );

  return [current.value, set];
}
