import { useEffect, useState } from "react";

/**
 * Returns whether Alt is held; false once the window loses focus.
 */
export function useIsAltHeld(): boolean {
  const [isAltHeld, setAltHeld] = useState<boolean>(false);

  useEffect(() => {
    function onKey(event: KeyboardEvent): void {
      setAltHeld(event.altKey);
    }

    function onBlur(): void {
      setAltHeld(false);
    }

    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", onKey);
    window.addEventListener("blur", onBlur);

    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", onKey);
      window.removeEventListener("blur", onBlur);
    };
  }, []);

  return isAltHeld;
}
