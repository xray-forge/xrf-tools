import { useInjection } from "@wirestate/react";
import { useEffect } from "react";

import { ActiveDocumentService } from "@/core/editing/services/active-document.service";

/**
 * Seals the active document's step wherever a control is let go: at a pointer-up, a lost focus and Enter. A click seals
 * before the control hears it, since one pressed from the keyboard has no pointer-up.
 */
export function useEditSeal(): void {
  const activeDocumentService: ActiveDocumentService = useInjection(ActiveDocumentService);

  useEffect(() => {
    function onRelease(): void {
      activeDocumentService.document?.history?.seal();
    }

    function onKeyDown(event: KeyboardEvent): void {
      if (event.key === "Enter") {
        onRelease();
      }
    }

    // On the window and bubbling, so a control's own listener has sent its last value by then.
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
