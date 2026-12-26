import { Nullable } from "@xrf/types";
import { useCallback, useSyncExternalStore } from "react";

/**
 * Id of the colour field whose picker is open, across the whole application.
 */
let openField: Nullable<string> = null;
const listeners: Set<() => void> = new Set();

function subscribe(listener: () => void): () => void {
  listeners.add(listener);

  return () => listeners.delete(listener);
}

function setOpenField(field: Nullable<string>): void {
  openField = field;
  listeners.forEach((listener: () => void) => listener());
}

/**
 * Tracks whether a colour field's picker is open; opening one closes any other.
 *
 * @param field - Unique id of the field.
 * @returns Whether the picker is open, and a function that toggles it.
 */
export function useOpenColorField(field: string): [boolean, () => void] {
  const isOpen: boolean = useSyncExternalStore(subscribe, () => openField === field);
  const toggle = useCallback(() => setOpenField(openField === field ? null : field), [field]);

  return [isOpen, toggle];
}
