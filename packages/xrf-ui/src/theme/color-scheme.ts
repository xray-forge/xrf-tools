import { ColorScheme } from "./tokens";

/**
 * Attribute of the document element that names the shown colour scheme, written by MUI and read by the theme's rules.
 *
 * `main-init.ts` repeats the literal, because it is inlined into the page before any module loads.
 */
export const COLOR_SCHEME_ATTRIBUTE: string = "data-color-scheme";

/**
 * Returns the selector that matches the document while it shows a colour scheme.
 */
export function toColorSchemeSelector(scheme: ColorScheme): string {
  return `[${COLOR_SCHEME_ATTRIBUTE}="${scheme}"]`;
}

/**
 * Returns the colour scheme the document shows, dark until one is set.
 */
export function readColorScheme(): ColorScheme {
  return document.documentElement.getAttribute(COLOR_SCHEME_ATTRIBUTE) === "light" ? "light" : "dark";
}

/**
 * Calls a listener on each change of the document's colour scheme, before the page paints in it.
 *
 * @param listener - Receives the scheme now shown.
 * @returns Function that stops watching.
 */
export function watchColorScheme(listener: (scheme: ColorScheme) => void): () => void {
  const observer: MutationObserver = new MutationObserver(() => listener(readColorScheme()));

  observer.observe(document.documentElement, { attributeFilter: [COLOR_SCHEME_ATTRIBUTE], attributes: true });

  return () => observer.disconnect();
}
