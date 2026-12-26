import { CloseRequestedEvent, Window } from "@tauri-apps/api/window";
import { useInjection } from "@wirestate/react";
import { systemCommands } from "@xrf/ipc/commands/system";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { useEffect } from "react";

import { UI_LOG } from "@/core/logging/lib/ui-log";
import { ToolLifecycleService } from "@/core/shell/services/tool-lifecycle";
import { resolveAppWindow } from "@/lib/tauri/app-window";

/**
 * Asks about unsaved or running work before the window closes.
 */
export function useWindowCloseGuard(): void {
  const lifecycle: ToolLifecycleService = useInjection(ToolLifecycleService);
  const log: Logger = useLogger(__MODULE_NAME__);

  useEffect(() => {
    const appWindow: Nullable<Window> = resolveAppWindow();

    if (!appWindow) {
      return;
    }

    // A non-null copy of the handle for the functions below.
    const target: Window = appWindow;

    let isActive: boolean = true;
    let unlisten: Nullable<() => void> = null;

    function guard(): void {
      target
        .onCloseRequested((event: CloseRequestedEvent) => {
          log.info("Window close requested, asking first:", target.label);

          event.preventDefault();
          lifecycle.requestExit(exit);
        })
        .then((it: () => void) => {
          if (isActive) {
            log.info("Guarding window close:", target.label);
            unlisten = it;
          } else {
            it();
          }
        })
        .catch((error: unknown) => log.error("Cannot guard window close:", target.label, error));
    }

    // Approved first, so a refused approval leaves the window guarded and the next close asks again. The page stops
    // listening just before closing, or it would be asked about its own close, and guards the window again when the
    // close fails. The log flush is bounded in time, so a stuck write cannot hold the close.
    function exit(): void {
      log.info("Approving window close:", target.label);

      systemCommands
        .approveWindowClose()
        .then(() => {
          log.info("Window close approved, closing:", target.label);

          return UI_LOG.flush();
        })
        .then(() => {
          unlisten?.();
          unlisten = null;

          return target.close();
        })
        .catch((error: unknown) => {
          log.error("Window close failed, the window stays guarded:", target.label, error);

          if (isActive && !unlisten) {
            guard();
          }
        });
    }

    guard();

    return () => {
      isActive = false;
      unlisten?.();
    };
  }, [lifecycle, log]);
}
