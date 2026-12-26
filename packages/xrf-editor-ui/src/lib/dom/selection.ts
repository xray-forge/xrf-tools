import { Nullable } from "@xrf/types";

/**
 * Clears the window's text selection.
 */
export function clearWindowTextSelection(): void {
  const selection: Nullable<Selection> = window.getSelection();

  // Clearing an empty selection would still fire `selectionchange`, though nothing changed.
  if (selection && !selection.isCollapsed) {
    selection.removeAllRanges();
  }
}
