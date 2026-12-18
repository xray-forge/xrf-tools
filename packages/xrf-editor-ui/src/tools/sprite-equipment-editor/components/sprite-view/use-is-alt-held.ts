import { useEffect, useState } from "react";

/**
 * Whether Alt is held, for a view to tell what a press would do with it before the press.
 *
 * @returns Whether it is; not once the window loses focus.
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
