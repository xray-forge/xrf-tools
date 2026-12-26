import { useCallback } from "react";

/**
 * Creates a setter that changes some fields of a value and keeps the rest.
 *
 * @param value - Whole value.
 * @param onChange - Called with the whole changed value.
 * @returns A callback that takes the changed fields.
 */
export function usePartialChange<T extends object>(value: T, onChange: (value: T) => void): (part: Partial<T>) => void {
  return useCallback((part: Partial<T>) => onChange({ ...value, ...part }), [value, onChange]);
}
