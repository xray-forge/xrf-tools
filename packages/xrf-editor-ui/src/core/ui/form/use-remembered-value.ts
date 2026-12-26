import { Nullable } from "@xrf/types";
import { useMemo } from "react";

import { EToolId } from "@/core/routing/tool";
import { getFieldValueStorageKey, IStoredValueCodec, textCodec, useStoredValue } from "@/core/storage";

export interface IRememberedValueOptions<T extends string> {
  /** Tool that owns this field. */
  tool: EToolId;
  /** Name of the field, unique only within its tool, for example `language`. */
  id: string;
  /** Value used when none is stored or the stored one is no longer allowed. */
  fallback: T;
  /** Values the field currently accepts. */
  allowed: ReadonlyArray<T>;
}

/**
 * Keeps a form value between sessions, under the storage key scheme of the path fields.
 *
 * @param options - Field identity, its fallback, and the values it accepts.
 * @param options.tool - Tool the field belongs to, which scopes its storage.
 * @param options.id - Field name within that tool.
 * @param options.fallback - Value used when no valid one is stored.
 * @param options.allowed - Values the field accepts.
 * @returns The value and a setter that also stores it.
 */
export function useRememberedValue<T extends string>({
  tool,
  id,
  fallback,
  allowed,
}: IRememberedValueOptions<T>): [T, (value: T) => void] {
  const codec: IStoredValueCodec<T> = useMemo(
    () => textCodec((stored: Nullable<string>) => (stored && allowed.includes(stored as T) ? (stored as T) : fallback)),
    [allowed, fallback]
  );

  // Read once, on the first render, and written only by the setter.
  return useStoredValue<T>(getFieldValueStorageKey(tool, id), codec);
}
