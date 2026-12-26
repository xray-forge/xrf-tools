import { Nullable } from "@xrf/types";

import { isModalOpen } from "@/lib/dom/modal";
import { isTextEntryTarget } from "@/lib/dom/text-entry";

/**
 * Returns whether a viewport the pointer enters may take the keyboard focus, so its keys work without a click.
 *
 * It may not while the window is unfocused, a text field or select has the focus, a dialog or menu is open, or a button
 * is held, as in a drag.
 *
 * @param pointer - Pointer entering the viewport.
 */
export function canFocusViewportOnHover(pointer: PointerEvent): boolean {
  const active: Nullable<Element> = document.activeElement;

  return (
    document.hasFocus() &&
    pointer.buttons === 0 &&
    !isTextEntryTarget(active) &&
    !(active instanceof HTMLSelectElement) &&
    // Listboxes do not count: code views and choice lists stay on screen as listboxes, and a popup's listbox keeps the
    // focus in its text field.
    !isModalOpen()
  );
}
