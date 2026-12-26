import { EmotionCache } from "@emotion/cache";
import { CacheProvider } from "@emotion/react";
import { ReactElement, ReactNode, useMemo } from "react";

import { CssBaseline, Theme, ThemeProvider } from "#/theme/styles";

import { getDocumentStyleCache } from "./cache";
import { createApplicationTheme } from "./creation";

import "./tailwind.css";
import "./base.css";
import "./syntax.css";

interface IThemeRootProps {
  /** Local storage key of the chosen colour scheme. */
  colorSchemeStorageKey: string;
  children?: ReactNode;
}

/**
 * Root that provides the application's stylesheets, MUI theme, style cache and baseline.
 *
 * It starts dark, remembers the scheme a viewer picks and never animates the switch.
 *
 * The `--xrf-*` variables come only from `getPreloadThemeCss`. The hosting page must inline that CSS into its head, or
 * utilities such as `surface-content`, `panel-section` and `bg-inset` resolve to nothing.
 */
export function ThemeRoot({ colorSchemeStorageKey, children }: IThemeRootProps): ReactElement {
  const theme: Theme = useMemo(() => createApplicationTheme(), []);
  const cache: EmotionCache = getDocumentStyleCache(document);

  return (
    <CacheProvider value={cache}>
      <ThemeProvider
        defaultMode={"dark"}
        disableTransitionOnChange={true}
        modeStorageKey={colorSchemeStorageKey}
        noSsr={true}
        theme={theme}
      >
        <CssBaseline enableColorScheme={true} />

        {children}
      </ThemeProvider>
    </CacheProvider>
  );
}
