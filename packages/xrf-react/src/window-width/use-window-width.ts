import { useSyncExternalStore } from "react";

/**
 * Subscribes to window resizes. It is declared outside the hook so its identity stays stable across renders.
 *
 * @returns The unsubscribe callback.
 */
function subscribe(onChange: () => void): () => void {
  window.addEventListener("resize", onChange);

  return () => window.removeEventListener("resize", onChange);
}

function getSnapshot(): number {
  return window.innerWidth;
}

/**
 * Tracks the viewport width.
 *
 * @returns `window.innerWidth` in CSS pixels, updated on every resize.
 */
export function useWindowWidth(): number {
  return useSyncExternalStore(subscribe, getSnapshot);
}
