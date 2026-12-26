// Type-only imports that augment MUI's types with `theme.vars` and the `MuiDataGrid` component slot.
import type {} from "@mui/material/themeCssVarsAugmentation";
import type {} from "@mui/x-data-grid/themeAugmentation";

import { inputBaseClasses, outlinedInputClasses } from "#/input";
import { cardActionAreaClasses } from "#/layout/card";
import { listItemButtonClasses } from "#/list";
import {
  ACCENT,
  COLOR_SCHEME_ATTRIBUTE,
  ColorScheme,
  CONTROL,
  DIALOG,
  DIVIDER,
  getGradientImage,
  getHeaderHighlightImage,
  INSET_FILL,
  LAYOUT,
  MONOSPACE,
  OVERLAY_BORDER,
  RADIUS,
  SHADOW,
  STATE,
  STATE_TONE,
  STATUS,
  SURFACE,
  TEXT,
  toColorSchemeSelector,
  toSharePercent,
} from "#/theme";
import { createTheme, PaletteOptions, Theme } from "#/theme/styles";

declare module "@mui/material/styles" {
  interface TypeBackground {
    /** Plane of the window's title bar, status bar, rails and docked panels. */
    frame: string;
  }

  interface TypeAction {
    /** Fill of the item the editor has open, as opposed to the keyboard selection. */
    current: string;
    /** Channels of the selection tone, see {@link toChannel}; MUI derives them when absent. */
    selectedChannel?: string;
  }
}

/**
 * Shadow variables, since MUI's flat `shadows` tuple cannot hold a value per colour scheme.
 */
const SHADOW_RAISED: string = "var(--xrf-shadow-raised)";
const SHADOW_OVERLAY: string = "var(--xrf-shadow-overlay)";

/**
 * Returns a translucent neutral fill of a state, which composites over any level.
 */
function toScrim(scheme: ColorScheme, share: number): string {
  return `color-mix(in srgb, ${STATE_TONE[scheme]} ${toSharePercent(share)}, transparent)`;
}

/**
 * Splits an opaque tone into the channels of a MUI `<key>Channel` token.
 *
 * @param tone - Opaque colour in `#rrggbb` form.
 * @returns Red, green and blue channels from 0 to 255, separated by spaces.
 */
function toChannel(tone: string): string {
  const value: number = Number.parseInt(tone.slice(1), 16);

  return `${(value >> 16) & 0xff} ${(value >> 8) & 0xff} ${value & 0xff}`;
}

/**
 * Creates the MUI palette of one colour scheme from the design tokens.
 */
function createColorSchemePalette(scheme: ColorScheme): PaletteOptions {
  return {
    primary: { main: ACCENT.primary.main[scheme], contrastText: ACCENT.primary.contrastText[scheme] },
    secondary: { main: ACCENT.secondary.main[scheme], contrastText: ACCENT.secondary.contrastText[scheme] },
    success: { main: STATUS.success.main[scheme] },
    warning: { main: STATUS.warning.main[scheme] },
    error: { main: STATUS.error.main[scheme] },
    background: {
      default: SURFACE.content[scheme],
      paper: SURFACE.overlay[scheme],
      frame: SURFACE.frame[scheme],
    },
    text: { primary: TEXT.primary[scheme], secondary: TEXT.secondary[scheme] },
    divider: DIVIDER[scheme],
    action: {
      hover: toScrim(scheme, STATE.hover[scheme]),
      hoverOpacity: STATE.hover[scheme],
      current: toScrim(scheme, STATE.current[scheme]),
      focus: toScrim(scheme, STATE.current[scheme]),
      focusOpacity: STATE.current[scheme],
      activatedOpacity: STATE.current[scheme],
      selected: toScrim(scheme, STATE.selected[scheme]),
      selectedOpacity: STATE.accentSelected[scheme],
      selectedChannel: toChannel(STATE_TONE[scheme]),
      disabledOpacity: STATE.disabledOpacity,
    },
  };
}

/**
 * Creates MUI's 25 shadow slots from three values: none, `raised` for 1 to 4 and `overlay` for the rest.
 */
function createShadows(): Theme["shadows"] {
  return [
    "none",
    ...new Array<string>(4).fill(SHADOW_RAISED),
    ...new Array<string>(20).fill(SHADOW_OVERLAY),
  ] as Theme["shadows"];
}

/**
 * Creates the application's MUI theme with both colour schemes and the component overrides.
 */
export function createApplicationTheme(): Theme {
  return createTheme({
    cssVariables: {
      colorSchemeSelector: COLOR_SCHEME_ATTRIBUTE,
    },
    defaultColorScheme: "dark",
    shape: {
      borderRadius: RADIUS.md,
    },
    shadows: createShadows(),
    typography: {
      // Segoe is the native font of Windows and covers Cyrillic; Roboto is the bundled fallback for other platforms.
      fontFamily: ["'Segoe UI Variable Text'", "'Segoe UI'", "'Roboto'", "system-ui", "sans-serif"].join(", "),
      fontSize: 13,
      h5: { fontWeight: 600 },
      h6: { fontWeight: 600, fontSize: "0.9375rem" },
      button: {
        textTransform: "none",
        fontWeight: 500,
      },
    },
    colorSchemes: {
      light: { palette: createColorSchemePalette("light") },
      dark: { palette: createColorSchemePalette("dark") },
    },
    components: {
      // Scrollbars are thinner than Chromium's default ones.
      MuiCssBaseline: {
        styleOverrides: (theme) => ({
          // Explicit selectors rather than `applyStyles`, whose descendant selector never matches `html`, which carries
          // the scheme attribute. Dark is the default scheme, hence the bare `:root`.
          ":root": {
            "--xrf-shadow-raised": SHADOW.raised.dark,
            "--xrf-shadow-overlay": SHADOW.overlay.dark,
          },
          [toColorSchemeSelector("light")]: {
            "--xrf-shadow-raised": SHADOW.raised.light,
            "--xrf-shadow-overlay": SHADOW.overlay.light,
          },
          // The doubled class outranks MUI's typography defaults regardless of injection order.
          ".monospace.monospace": MONOSPACE,
          "*::-webkit-scrollbar": { width: 10, height: 10 },
          "*::-webkit-scrollbar-track": { backgroundColor: "transparent" },
          "*::-webkit-scrollbar-thumb": {
            backgroundColor: (theme.vars ?? theme).palette.divider,
            borderRadius: RADIUS.sm,
          },
          "*::-webkit-scrollbar-thumb:hover": {
            backgroundColor: (theme.vars ?? theme).palette.text.secondary,
          },
        }),
      },
      // Removes MUI's dark elevation overlay, which tints `paper`.
      MuiPaper: {
        styleOverrides: {
          root: { backgroundImage: "none" },
        },
      },
      // `caption`, `button` and `overline` render as an inline span, where MUI's `noWrap` has no effect and a long line
      // gets no ellipsis.
      MuiTypography: {
        styleOverrides: {
          noWrap: { display: "block" },
        },
      },
      // Neutral command bar instead of Material's accent bar.
      MuiAppBar: {
        defaultProps: { color: "default", elevation: 0 },
        styleOverrides: {
          // No divider beneath: the title bar, the rails and the status bar form one continuous frame.
          root: ({ theme }) => ({ backgroundColor: (theme.vars ?? theme).palette.background.frame }),
        },
      },
      MuiToolbar: {
        defaultProps: { variant: "dense" },
        styleOverrides: {
          dense: { minHeight: LAYOUT.toolbarHeight },
          // Keeps the first control close to the window's edge, as a desktop command bar does.
          gutters: ({ theme }) => ({
            paddingLeft: 4,
            paddingRight: 4,
            [theme.breakpoints.up("sm")]: { paddingLeft: 4, paddingRight: 4 },
          }),
        },
      },
      MuiListItemButton: {
        styleOverrides: {
          // Replaces MUI's `primary.main` tint with the shared `selected` one.
          root: ({ theme }) => ({
            paddingTop: 4,
            paddingBottom: 4,
            [`&.${listItemButtonClasses.selected}`]: {
              backgroundColor: (theme.vars ?? theme).palette.action.selected,
              [`&:hover, &.${listItemButtonClasses.focusVisible}`]: {
                backgroundColor: (theme.vars ?? theme).palette.action.selected,
              },
            },
          }),
        },
      },
      // An accordion is a `Paper` but sits inline on a page, so it takes the inset fill rather than the overlay level.
      MuiAccordion: {
        defaultProps: { elevation: 0, disableGutters: true },
        styleOverrides: {
          root: ({ theme }) => ({
            backgroundColor: INSET_FILL,
            border: `1px solid ${(theme.vars ?? theme).palette.divider}`,
            borderRadius: RADIUS.md,
            "&::before": { display: "none" },
          }),
        },
      },
      MuiListItemIcon: {
        styleOverrides: {
          root: { minWidth: 32 },
        },
      },
      MuiListItemText: {
        styleOverrides: {
          primary: { fontSize: "0.8125rem" },
          secondary: { fontSize: "0.75rem" },
        },
      },
      MuiTabs: {
        styleOverrides: {
          root: { minHeight: LAYOUT.toolbarHeight },
        },
      },
      MuiTab: {
        styleOverrides: {
          root: { minHeight: LAYOUT.toolbarHeight, textTransform: "none", fontSize: "0.8125rem" },
        },
      },
      MuiIconButton: {
        defaultProps: { size: "small" },
      },
      MuiTooltip: {
        defaultProps: { enterDelay: 400 },
        styleOverrides: {
          tooltip: ({ theme }) => ({
            backgroundColor: (theme.vars ?? theme).palette.background.paper,
            color: (theme.vars ?? theme).palette.text.primary,
            border: `1px solid ${OVERLAY_BORDER.light}`,
            boxShadow: SHADOW_OVERLAY,
            fontSize: "0.75rem",
            ...theme.applyStyles("dark", { border: `1px solid ${OVERLAY_BORDER.dark}` }),
          }),
        },
      },
      // Glass is safe here because cards sit only on the application background. The inset bevels are for cards alone.
      MuiCard: {
        defaultProps: { variant: "outlined" },
        styleOverrides: {
          root: ({ theme }) => ({
            borderRadius: LAYOUT.surfaceRadius,
            borderColor: `color-mix(in srgb, ${(theme.vars ?? theme).palette.text.primary} 12%, transparent)`,
            backgroundColor: (theme.vars ?? theme).palette.background.frame,
            "--xrf-card-opacity": "75%",
            "--xrf-card-disabled-opacity": "35%",
            "--xrf-card-hover-opacity": "25%",
            "--xrf-card-edge": "45%",
            "@supports (backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px))": {
              backgroundColor: `color-mix(in srgb, ${(theme.vars ?? theme).palette.background.frame} var(--xrf-card-opacity), transparent)`,
              backdropFilter: "blur(18px) saturate(140%)",
              WebkitBackdropFilter: "blur(18px) saturate(140%)",
              boxShadow: [
                `inset 1px 1px 0 color-mix(in srgb, ${theme.palette.common.white} var(--xrf-card-edge), transparent)`,
                `inset -1px -1px 0 color-mix(in srgb, ${theme.palette.common.white} 5%, transparent)`,
                SHADOW_RAISED,
              ].join(", "),
            },
            ...theme.applyStyles("dark", {
              "--xrf-card-edge": "10%",
            }),
            transition: "background-color 140ms ease, border-color 140ms ease",
            [`&:has(> .${cardActionAreaClasses.root}):hover`]: {
              "--xrf-card-opacity": "var(--xrf-card-hover-opacity)",
              borderColor: (theme.vars ?? theme).palette.primary.main,
            },
          }),
        },
      },
      MuiButton: {
        defaultProps: { disableElevation: true },
      },
      MuiDialog: {
        defaultProps: { closeAfterTransition: false },
        styleOverrides: {
          paper: ({ theme }) => ({
            border: `1px solid ${OVERLAY_BORDER.light}`,
            ...theme.applyStyles("dark", { border: `1px solid ${OVERLAY_BORDER.dark}` }),
          }),
        },
      },
      // Keeps the thumb's hit area inside the 16px padding of panels and popovers. MUI's own is 42px wide and made the
      // container scroll sideways.
      MuiSlider: {
        styleOverrides: {
          thumb: { "&::after": { height: 24, width: 24 } },
        },
      },
      // In light the overlay and the content are both `#ffffff`, so only the border and the shadow show the elevation.
      MuiPopover: {
        styleOverrides: {
          paper: ({ theme }) => ({
            border: `1px solid ${OVERLAY_BORDER.light}`,
            boxShadow: SHADOW_OVERLAY,
            ...theme.applyStyles("dark", { border: `1px solid ${OVERLAY_BORDER.dark}` }),
          }),
        },
      },
      MuiMenu: {
        styleOverrides: {
          paper: ({ theme }) => ({
            border: `1px solid ${OVERLAY_BORDER.light}`,
            boxShadow: SHADOW_OVERLAY,
            ...theme.applyStyles("dark", { border: `1px solid ${OVERLAY_BORDER.dark}` }),
          }),
        },
      },
      MuiDialogTitle: {
        styleOverrides: {
          root: ({ theme }) => ({
            boxSizing: "border-box",
            minHeight: DIALOG.headerMinHeight,
            padding: theme.spacing(DIALOG.headerPaddingY, DIALOG.paddingX),
            backgroundColor: (theme.vars ?? theme).palette.background.frame,
            backgroundImage: getHeaderHighlightImage("light"),
            ...theme.applyStyles("dark", { backgroundImage: getHeaderHighlightImage("dark") }),
          }),
        },
      },
      // The body takes the reading plane with its gradient, while the title and the actions take the frame.
      MuiDialogContent: {
        defaultProps: { dividers: true },
        styleOverrides: {
          root: ({ theme }) => ({
            backgroundColor: (theme.vars ?? theme).palette.background.default,
            backgroundAttachment: "fixed",
            backgroundImage: getGradientImage("light"),
            padding: theme.spacing(DIALOG.contentPaddingY, DIALOG.paddingX),
            ...theme.applyStyles("dark", { backgroundImage: getGradientImage("dark") }),
          }),
        },
      },
      MuiDialogActions: {
        defaultProps: { disableSpacing: true },
        styleOverrides: {
          root: ({ theme }) => ({
            gap: theme.spacing(DIALOG.gap),
            padding: theme.spacing(DIALOG.actionsPaddingY, DIALOG.paddingX),
            backgroundColor: (theme.vars ?? theme).palette.background.frame,
            backgroundImage: getHeaderHighlightImage("light"),
            ...theme.applyStyles("dark", { backgroundImage: getHeaderHighlightImage("dark") }),
          }),
        },
      },
      MuiTextField: {
        defaultProps: { size: "small" },
      },
      // A field is an inset: translucent to show the host's gradient, and bordered because the fill alone barely shows
      // on the dark content plane.
      MuiOutlinedInput: {
        styleOverrides: {
          root: ({ theme }) => ({
            borderRadius: RADIUS.sm,
            backgroundColor: INSET_FILL,
            [`& .${outlinedInputClasses.notchedOutline}`]: {
              borderColor: (theme.vars ?? theme).palette.divider,
            },
            // Gives every small control one height, regardless of its input type.
            [`&.${inputBaseClasses.sizeSmall}:not(.${inputBaseClasses.multiline}) .${outlinedInputClasses.input}`]: {
              height: CONTROL.smallHeight - CONTROL.smallInputPaddingY * 2,
              minHeight: CONTROL.smallHeight - CONTROL.smallInputPaddingY * 2,
            },
          }),
        },
      },
      MuiDataGrid: {
        defaultProps: {
          density: "compact",
          disableRowSelectionOnClick: true,
        },
        styleOverrides: {
          root: {
            border: "none",
          },
        },
      },
    },
  });
}
