import { isTauri } from "@tauri-apps/api/core";
import { systemCommands } from "@xrf/ipc/commands/system";
import { Logger } from "@xrf/logging";
import { useEffect, useRef } from "react";

const log: Logger = new Logger(__MODULE_NAME__);

/**
 * Asks the backend once to show the window, which is created hidden, when the first screen is drawn.
 *
 * The backend shows each window only once, so a page reload changes nothing.
 */
export function useShowWhenReady(): void {
  const isAsked = useRef<boolean>(false);

  useEffect(() => {
    if (isAsked.current || !isTauri()) {
      return;
    }

    isAsked.current = true;

    // The first frame after the commit paints the screen, and the second follows that paint.
    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        systemCommands.revealWindow().catch((error: unknown) => {
          log.error("Failed to reveal the window, which shows once the backend stops waiting:", error);
        });
      });
    });
  }, []);
}
