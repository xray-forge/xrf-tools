import { Nullable } from "@xrf/types";
import { createContext, useCallback, useContext, useEffect, useMemo, useRef } from "react";

/**
 * Registry through which a form tells its fields that it was submitted.
 */
export interface IFormCommitRegistry {
  /** Registers a field's callback and returns the function that removes it. */
  join: (commit: () => void) => () => void;
  /** Calls every registered callback. */
  commit: () => void;
}

/**
 * Registry of the enclosing form, or `null` for a field outside a form, as in a side panel or toolbar.
 */
export const FormCommitContext = createContext<Nullable<IFormCommitRegistry>>(null);

/**
 * Creates the registry a form provides to its fields through `FormCommitContext`.
 *
 * Fields register themselves with `useCommitOnSubmit`, so the form need not list them.
 *
 * @returns The registry, stable for the life of the form.
 */
export function useFormCommitRegistry(): IFormCommitRegistry {
  const members = useRef<Set<() => void>>(new Set());

  const join = useCallback((commit: () => void): (() => void) => {
    members.current.add(commit);

    return () => {
      members.current.delete(commit);
    };
  }, []);

  const commit = useCallback((): void => {
    for (const member of members.current) {
      member();
    }
  }, []);

  return useMemo(() => ({ commit, join }), [commit, join]);
}

/**
 * Calls back when the enclosing form is submitted; does nothing outside a form.
 *
 * The latest callback is always used, so it need not be memoized.
 *
 * @param onCommit - Called on submission.
 */
export function useCommitOnSubmit(onCommit: () => void): void {
  const registry: Nullable<IFormCommitRegistry> = useContext(FormCommitContext);
  const onCommitRef = useRef<() => void>(onCommit);

  onCommitRef.current = onCommit;

  useEffect(() => {
    if (!registry) {
      return;
    }

    return registry.join(() => onCommitRef.current());
  }, [registry]);
}
