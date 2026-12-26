import { Nullable } from "@xrf/types";

/**
 * Editable elements, which keep the webview's menu as their only clipboard menu.
 *
 * The attribute is matched instead of `isContentEditable`, so an editable ancestor counts and jsdom supports it.
 */
const EDITABLE_SELECTOR: string = "input, textarea, [contenteditable]:not([contenteditable='false'])";

/**
 * Returns whether an event target is inside an editable element.
 */
function isEditableTarget(target: Nullable<EventTarget>): boolean {
  return Boolean(target instanceof Element && target.closest(EDITABLE_SELECTOR));
}

/**
 * Suppresses the webview's context menu outside editable elements.
 *
 * @returns Restores the webview's menu.
 */
export function suppressNativeContextMenu(): () => void {
  function onContextMenu(event: MouseEvent): void {
    if (!isEditableTarget(event.target)) {
      event.preventDefault();
    }
  }

  document.addEventListener("contextmenu", onContextMenu);

  return () => document.removeEventListener("contextmenu", onContextMenu);
}
