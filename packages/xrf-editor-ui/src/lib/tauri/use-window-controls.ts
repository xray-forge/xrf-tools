import { Window } from "@tauri-apps/api/window";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";
import { useCallback, useEffect, useState } from "react";

import { resolveAppWindow } from "@/lib/tauri/app-window";

export interface IWindowControls {
  /** Whether the window can be controlled; false outside a Tauri webview. */
  isAvailable: boolean;
  isMaximized: boolean;
  minimize: () => void;
  toggleMaximize: () => void;
  close: () => void;
}

/**
 * Returns the state and controls of the window for a custom title bar.
 *
 * The maximized state follows the window, since a snap gesture or the keyboard can also change it.
 */
export function useWindowControls(): IWindowControls {
  const [appWindow] = useState<Nullable<Window>>(resolveAppWindow);
  const [isMaximized, setMaximized] = useState<boolean>(false);

  const minimize = useCallback(() => {
    appWindow?.minimize().catch(Logger.error);
  }, [appWindow]);

  const toggleMaximize = useCallback(() => {
    appWindow?.toggleMaximize().catch(Logger.error);
  }, [appWindow]);

  const close = useCallback(() => {
    appWindow?.close().catch(Logger.error);
  }, [appWindow]);

  useEffect(() => {
    if (!appWindow) {
      return;
    }

    let isActive: boolean = true;

    function sync(): void {
      appWindow
        ?.isMaximized()
        .then((next: boolean) => {
          if (isActive) {
            setMaximized(next);
          }
        })
        .catch(Logger.error);
    }

    sync();

    // A resize event covers every way to maximize, including snap layouts, the taskbar menu and Win+Up.
    const unlisten: Promise<() => void> = appWindow.onResized(sync);

    return () => {
      isActive = false;
      unlisten.then((it: () => void) => it()).catch(Logger.error);
    };
  }, [appWindow]);

  return { isAvailable: appWindow !== null, isMaximized, minimize, toggleMaximize, close };
}
