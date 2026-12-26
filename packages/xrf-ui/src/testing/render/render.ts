import { render, RenderResult } from "@testing-library/react";
import { createElement, Fragment, PropsWithChildren, ReactElement, ReactNode } from "react";

import { ThemeRoot } from "#/theme/root";

export interface IRenderWithThemeOptions {
  /** Whether to mount everything twice, as a development build does, to test state held across a remount. */
  isStrict?: boolean;
}

/**
 * Storage key of a test's colour scheme, separate from the application's key.
 */
const TEST_COLOR_SCHEME_STORAGE_KEY: string = "xrf-ui-test-color-scheme";

function ThemeWrapper({ children }: PropsWithChildren): ReactElement {
  return createElement(ThemeRoot, { colorSchemeStorageKey: TEST_COLOR_SCHEME_STORAGE_KEY }, children);
}

/**
 * Renders a kit component under `ThemeRoot` alone, so one that needs more than the theme fails in its test.
 *
 * @param ui - Content to render.
 * @param options - Render options.
 * @param options.isStrict - Whether to mount twice, as a development build does.
 * @returns The Testing Library render result.
 */
export function renderWithTheme(ui: ReactNode, { isStrict = false }: IRenderWithThemeOptions = {}): RenderResult {
  const result: RenderResult = render(createElement(Fragment, null, ui), {
    wrapper: ThemeWrapper,
    reactStrictMode: isStrict,
  });

  // Wraps the content in a fragment as the first render did; otherwise React would remount it and lose its state.
  return { ...result, rerender: (next: ReactNode): void => result.rerender(createElement(Fragment, null, next)) };
}
