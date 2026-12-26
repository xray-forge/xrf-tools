import { useInjection } from "@wirestate/react";
import { useEffect } from "react";

import { ActiveDocumentService } from "@/core/editing/services/active-document.service";

/**
 * Seals the active document's step when a control is released: on pointer up, lost focus and Enter.
 *
 * A click seals before the control handles it, because a control pressed from the keyboard has no pointer-up.
 */
export function useEditSeal(): void {
  const activeDocumentService: ActiveDocumentService = useInjection(ActiveDocumentService);

  useEffect(() => {
    function onRelease(): void {
      activeDocumentService.document?.history.seal();
    }

    function onKeyDown(event: KeyboardEvent): void {
      if (event.key === "Enter") {
        onRelease();
      }
    }

    // On the window in the bubbling phase, so a control's own listener has already sent its last value.
    window.addEventListener("pointerup", onRelease);
    window.addEventListener("pointercancel", onRelease);
    window.addEventListener("focusout", onRelease);
    window.addEventListener("keydown", onKeyDown);
    window.addEventListener("click", onRelease, true);

    return () => {
      window.removeEventListener("pointerup", onRelease);
      window.removeEventListener("pointercancel", onRelease);
      window.removeEventListener("focusout", onRelease);
      window.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("click", onRelease, true);
    };
  }, [activeDocumentService]);
}
