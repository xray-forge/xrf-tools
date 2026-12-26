import { COLOR_SCHEME_ATTRIBUTE } from "#/theme";

// Imports the module directly, because the family's index also loads `ThemeRoot` and its stylesheets, and this runs in
// Node.
import { getPreloadThemeCss } from "../src/theme/root/preload";
import { COLOR_SCHEME_STORAGE_KEY } from "./color-scheme-storage";

/**
 * Id of the preload stylesheet, by which `preview.tsx` rewrites it on a hot update.
 */
export const PRELOAD_STYLE_ID: string = "xrf-storybook-preload-theme";

/**
 * Returns the script that sets the colour scheme on the document before the first paint.
 *
 * The scheme comes from the toolbar's `globals` in the URL, then from the one MUI stored, then defaults to dark.
 */
function getSchemeScript(): string {
  return `(() => {
  const element = document.documentElement;
  let scheme = "dark";

  try {
    const globals = new URLSearchParams(window.location.search).get("globals") ?? "";
    const fromUrl = /(?:^|;)scheme:(light|dark)(?:;|$)/.exec(globals)?.[1];
    const stored = window.localStorage.getItem(${JSON.stringify(COLOR_SCHEME_STORAGE_KEY)});

    scheme = fromUrl ?? (stored === "light" || stored === "dark" ? stored : "dark");
  } catch {}

  element.setAttribute(${JSON.stringify(COLOR_SCHEME_ATTRIBUTE)}, scheme);
})();`;
}

/**
 * Styles that paint Storybook's own preview states and the bare page with the theme's variables; they are white by
 * default.
 */
const PREVIEW_STATE_CSS: string = `
html,
body,
.sb-preparing-story,
.sb-preparing-docs,
.sb-nopreview,
.sb-errordisplay {
  background: var(--mui-palette-background-default);
  color: var(--mui-palette-text-primary);
}

.sb-nopreview_main,
.sb-nopreview_main * {
  background: var(--mui-palette-background-paper);
  color: var(--mui-palette-text-primary);
}

.sb-loader {
  border-color: var(--mui-palette-divider);
  border-top-color: var(--mui-palette-primary-main);
  mix-blend-mode: normal;
}
`;

/**
 * Builds the markup for the preview iframe's head: the scheme, the first-paint stylesheet and Storybook's own states.
 *
 * @returns Markup appended to Storybook's preview head.
 */
export function getPreviewHeadHtml(): string {
  return [
    `<script>${getSchemeScript()}</script>`,
    `<style id="${PRELOAD_STYLE_ID}">${getPreloadThemeCss()}</style>`,
    `<style>${PREVIEW_STATE_CSS}</style>`,
  ].join("\n");
}
