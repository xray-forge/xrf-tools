import type { Decorator, Preview } from "@storybook/react-vite";
import { ReactElement, ReactNode, useEffect } from "react";

import { ColorScheme } from "#/theme";
import { getPreloadThemeCss, ThemeRoot } from "#/theme/root";
import { useColorScheme } from "#/theme/styles";

import { COLOR_SCHEME_STORAGE_KEY } from "./color-scheme-storage";
import { PRELOAD_STYLE_ID } from "./preview-head";

/**
 * Writes the preload stylesheet into the element the preview head created, so a hot theme update needs no restart.
 */
function installPreloadTheme(): void {
  const style: HTMLStyleElement =
    (document.getElementById(PRELOAD_STYLE_ID) as HTMLStyleElement | null) ?? document.createElement("style");

  style.id = PRELOAD_STYLE_ID;
  style.textContent = getPreloadThemeCss();
  document.head.prepend(style);
}

installPreloadTheme();

interface IColorSchemeSyncProps {
  scheme: ColorScheme;
  children: ReactNode;
}

/**
 * Passes the toolbar's scheme to MUI, which writes the document attribute that scheme-dependent rules read.
 */
function ColorSchemeSync({ scheme, children }: IColorSchemeSyncProps): ReactNode {
  const { setMode } = useColorScheme();

  useEffect(() => {
    setMode(scheme);
  }, [scheme, setMode]);

  return children;
}

/**
 * Wraps every story in the kit's theme on the reading plane, in the toolbar's scheme.
 */
function withThemeRoot(...[Story, context]: Parameters<Decorator>): ReactElement {
  return (
    <ThemeRoot colorSchemeStorageKey={COLOR_SCHEME_STORAGE_KEY}>
      <ColorSchemeSync scheme={context.globals.scheme === "light" ? "light" : "dark"}>
        <div className={"min-h-screen surface-content p-6 text-text-primary"}>
          <Story />
        </div>
      </ColorSchemeSync>
    </ThemeRoot>
  );
}

const preview: Preview = {
  decorators: [withThemeRoot],
  globalTypes: {
    scheme: {
      description: "Colour scheme",
      toolbar: {
        title: "Scheme",
        icon: "mirror",
        items: [
          { value: "dark", title: "Dark", icon: "moon" },
          { value: "light", title: "Light", icon: "sun" },
        ],
        dynamicTitle: true,
      },
    },
  },
  initialGlobals: {
    scheme: "dark",
  },
  parameters: {
    layout: "fullscreen",
    controls: { expanded: true },
  },
};

export default preview;
