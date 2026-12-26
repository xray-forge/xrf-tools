import { Nullable } from "@xrf/types";

/**
 * Calls a listener when the device pixel ratio changes, as on a move to another screen or a page zoom.
 *
 * @param listener - Receives the new ratio of device pixels to CSS pixels.
 * @returns Stops watching.
 */
export function watchDevicePixelRatio(listener: (ratio: number) => void): () => void {
  if (typeof window.matchMedia !== "function") {
    return () => undefined;
  }

  let query: Nullable<MediaQueryList> = null;

  // A media query matches only one ratio, so each change starts a new query for the new ratio.
  function watch(): void {
    query = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
    query.addEventListener("change", onChange, { once: true });
  }

  function onChange(): void {
    watch();
    listener(window.devicePixelRatio);
  }

  watch();

  return () => query?.removeEventListener("change", onChange);
}
