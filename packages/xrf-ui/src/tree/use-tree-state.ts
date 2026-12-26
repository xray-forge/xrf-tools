import { Nullable } from "@xrf/types";
import { useCallback, useState } from "react";

import { getAncestorDirectoryIds } from "./path-tree";

export interface IUseTreeState {
  expandedIds: ReadonlySet<string>;
  /** Selected row, which is also the keyboard cursor. */
  selectedId: Nullable<string>;
  toggleExpanded: (id: string) => void;
  expand: (id: string) => void;
  expandAll: (ids: Iterable<string>) => void;
  select: (id: Nullable<string>) => void;
  /** Selects a node and expands the directories above it. */
  reveal: (id: string) => void;
}

export interface IUseTreeStateOptions {
  /** Ids expanded on the first render. */
  initialExpandedIds?: Iterable<string>;
}

/**
 * Holds the expansion and selection of one tree, so its owner can select and reveal rows.
 *
 * Selecting a node never expands anything; only `reveal` does both.
 *
 * @param options - Starting expansion.
 * @param options.initialExpandedIds - Ids expanded on the first render.
 * @returns The tree's state and the operations that change it.
 */
export function useTreeState({ initialExpandedIds }: IUseTreeStateOptions = {}): IUseTreeState {
  const [expandedIds, setExpandedIds] = useState<ReadonlySet<string>>(() => new Set(initialExpandedIds));
  const [selectedId, setSelectedId] = useState<Nullable<string>>(null);

  const toggleExpanded = useCallback((id: string): void => {
    setExpandedIds((current: ReadonlySet<string>) => {
      const next: Set<string> = new Set(current);

      if (!next.delete(id)) {
        next.add(id);
      }

      return next;
    });
  }, []);

  const expandAll = useCallback((ids: Iterable<string>): void => {
    setExpandedIds((current: ReadonlySet<string>) => {
      const missing: Array<string> = [...ids].filter((id: string) => !current.has(id));

      // Returns the same set when nothing is missing, so no render follows.
      return missing.length ? new Set([...current, ...missing]) : current;
    });
  }, []);

  const expand = useCallback((id: string): void => expandAll([id]), [expandAll]);

  const select = useCallback((id: Nullable<string>): void => setSelectedId(id), []);

  const reveal = useCallback(
    (id: string): void => {
      expandAll(getAncestorDirectoryIds(id));
      setSelectedId(id);
    },
    [expandAll]
  );

  return { expandedIds, selectedId, toggleExpanded, expand, expandAll, select, reveal };
}
