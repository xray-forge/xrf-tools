import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow, Window } from "@tauri-apps/api/window";
import { Nullable } from "@xrf/types";

/**
 * Returns the current Tauri window, or null outside a Tauri webview.
 *
 * Call it when needed rather than at module scope: Tauri's accessor throws under `vite preview` and in tests.
 */
export function resolveAppWindow(): Nullable<Window> {
  if (!isTauri()) {
    return null;
  }

  try {
    return getCurrentWindow();
  } catch {
    return null;
  }
}
