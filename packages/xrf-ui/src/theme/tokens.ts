/**
 * Colour schemes that every scheme-dependent token is stated for.
 */
export type ColorScheme = "light" | "dark";

/**
 * Colour scheme modes the application offers.
 */
export const COLOR_SCHEME_MODES = ["light", "dark", "system"] as const;

export type ColorSchemeMode = (typeof COLOR_SCHEME_MODES)[number];

export const DEFAULT_COLOR_SCHEME_MODE: ColorSchemeMode = "dark";

/**
 * Corner radii in pixels, within the 4 to 8 of most Windows 11 controls.
 */
export const RADIUS = {
  sm: 4,
  md: 6,
  lg: 8,
} as const;

export const BADGE_FONT_SIZE = "0.625rem";

/**
 * Backdrops of a picture, with `backdrop` as the default, and the checkerboard behind transparent ones.
 */
export const VIEWPORT = {
  backdrop: "#353535",
  backdropGrey: "#808080",
  backdropLight: "#d9d9d9",
  checkerboardDark: "#707070",
  checkerboardLight: "#808080",
  /** Side of one checkerboard square, in CSS pixels. */
  checkerboardSquare: 10,
  /** Plain dark colour of a textured slab's edges and back, which tells them from the texture. */
  slabEdge: "#1a1a1a",
} as const;

/**
 * Delay before an operation shows a loader, in milliseconds.
 */
export const PROGRESS_DELAY = {
  normal: 500,
  /** Delay for a surface that usually answers fast, where half a second looks like a hang. */
  short: 100,
} as const;

/**
 * Diagonal accent gradient over the frame and the reading plane, as alpha shares of its two ends.
 */
export const GRADIENT = {
  /** Angle in degrees, clockwise from up as in CSS. */
  angle: 135,
  /** Cool end, at the gradient's origin. */
  secondary: { light: 0.05, dark: 0.05 },
  /** Warm end. */
  primary: { light: 0.05, dark: 0.03 },
} as const;

/**
 * Formats a share from 0 to 1 as a percentage for `color-mix`.
 */
export function toSharePercent(share: number): string {
  return `${share * 100}%`;
}

export const LAYOUT = {
  /** Corner radius of a card on the application background. */
  surfaceRadius: RADIUS.lg,
  /**
   * Height shared by file headers and panel title rows, so they form one line across the window.
   */
  headerHeight: 40,
  /** Width of a rail: its button with the space on either side. */
  railWidth: 36,
  /** Side of every control in either rail. */
  railButtonSize: 28,
  /** Icon of a rail button, sized to fill it. */
  railButtonIconSize: 20,
  /** Unread count inside a rail button, which fits the capped `99+` label. */
  railBadgeHeight: 14,
  railBadgeMinWidth: 14,
  railBadgeFontSize: BADGE_FONT_SIZE,
  railBadgePaddingX: 3,
  /** Minimum height of a dense `MuiToolbar` and of `MuiTab`; the title bar does not use it. */
  toolbarHeight: 40,
  statusBarHeight: 28,
  /** Height of the window's only top band, which holds the caption and the active application's toolbar. */
  titleBarHeight: 36,
  windowControlWidth: 36,
  windowControlHeight: 36,
  /** Width of a slider in a toolbar popover. */
  toolbarSliderWidth: 200,
  /** Width of the motion picker, which fits a name such as `norm_walk_fwd_1`. */
  motionPickerWidth: 260,
  /** Width of the frame counter beside the motion slider, which fits four digits on each side. */
  motionCounterWidth: 118,
  /** Maximum width of a column of labelled rows. */
  readingColumnWidth: 860,
  /** Width of the label column in such a row, which fits `External normal map` on one line. */
  readingLabelWidth: 200,
} as const;

/**
 * Sizes of form controls.
 */
export const CONTROL = {
  /** Side of a compact editor action, in the caption and beside content. */
  editorActionSize: 24,
  editorActionIconSize: 16,
  editorActionFontSize: "0.75rem",
  /** Height of a `size="small"` input, which is the theme's default size. */
  smallHeight: 38,
  /** MUI's `sizeSmall` padding above and below the input; the line box takes the rest. */
  smallInputPaddingY: 8.5,
  /** Maximum height of a select's list, about eight entries before it scrolls. */
  selectMenuMaxHeight: 320,
} as const;

/**
 * Sizes and tints of a slider with a reference and a recommended range (`ReferenceSlider`).
 */
export const SLIDER_REFERENCE = {
  /** Height of the rail, taller than the track so the band shows behind the filled part. */
  railHeight: 6,
  /** Height of the reference's notch, which stands out of the track. */
  notchHeight: 12,
  notchWidth: 2,
  /** Shares of the text colour outside the band and of the success colour within it. */
  railShare: 0.2,
  bandShare: 0.55,
  /** Share of the error colour past the useful end. */
  wastedShare: 0.55,
  /** Reset button beside the readout, sized to the readout's line. */
  resetIconSize: 14,
  resetPadding: 1,
} as const;

/**
 * Sizes of a form that is the main content: the picker screens and the settings dialog.
 */
export const FORM = {
  controlRadius: RADIUS.md,
  controlHeight: 32,
  inlineRowPaddingX: 8,
  inlineRowPaddingY: 8,
} as const;

/**
 * Dialog spacing in theme spacing units, with the header's minimum height in pixels.
 */
export const DIALOG = {
  paddingX: 3,
  headerPaddingY: 1.5,
  contentPaddingY: 3,
  actionsPaddingY: 1.5,
  gap: 1,
  headerMinHeight: 56,
  maxHeight: "64vh",
} as const;

/**
 * Sizes of explorer trees, in pixels.
 */
export const TREE = {
  rowHeight: 28,
  actionIconSize: 16,
  iconWidth: 18,
  iconSize: 17,
  iconGap: 4,
  indent: 14,
} as const;

/**
 * Sizes of source listings with a line gutter.
 */
export const CODE = {
  /** Height of one virtualized line, in pixels. */
  lineHeight: 20,
  /** Padding on each side of the gutter's contents. */
  gutterPaddingX: 8,
  /** Gap between a gutter mark and its line number. */
  gutterGap: 4,
  /** Minimum gutter width in digits, so short files share one gutter width. */
  minimumGutterDigits: 3,
  /** Size of a gutter mark, slightly smaller than the line number. */
  markIconSize: 13,
  /** Line height of a plain listing, as a ratio of the font size. */
  lineHeightRatio: 1.6,
  /** Space between the gutter and a line's first character. */
  contentPaddingX: 10,
} as const;

/**
 * Sizes of the side panels on both sides.
 */
export const PANEL = {
  defaultWidth: 300,
  minWidth: 200,
  maxWidth: 640,
  maxWidthRatio: 0.5,
  actionIconSize: 16,
  contentPadding: 2,
  headerPaddingY: 1.5,
  sectionPaddingY: 1.5,
  sectionContentGap: 1,
  propertyPaddingY: 0.75,
  propertyValueGap: 0.25,
  contentLineHeight: 1.6,
} as const;

/**
 * Sizes of toolbar popovers, which share one width so their columns line up.
 */
export const POPOVER = {
  width: 304,
  /** Width for rows of several named choices. */
  wideWidth: 368,
  /** Width of a row's label column; a longer name is truncated. */
  labelWidth: 96,
  /** Width of a slider's value column, which fits five characters and a reset button. */
  readoutWidth: 56,
  /** Height of a select or text field in a row, lower than in a form. */
  inputHeight: 24,
  /** Padding above and below a field's text; the line box takes the rest. */
  inputPaddingY: 3,
} as const;

/**
 * Font of text compared by eye: identifiers, engine paths, archive entry names and file positions.
 */
export const MONOSPACE = {
  fontFamily: "'Cascadia Mono', 'Consolas', monospace",
  fontSize: "0.75rem",
} as const;

/**
 * Advance width of one {@link MONOSPACE} character, in pixels.
 */
export const MONOSPACE_CHARACTER_WIDTH: number = 7.25;

export const ACCENT = {
  // The light tone is `#ffa200` darkened along its own hue, so the accent matches the logo.
  primary: {
    main: { light: "#9c5a00", dark: "#f5aa4d" },
    contrastText: { light: "#ffffff", dark: "#332414" },
  },
  secondary: {
    main: { light: "#56649c", dark: "#8e9ada" },
    contrastText: { light: "#ffffff", dark: "#20253f" },
  },
} as const;

export const STATUS = {
  success: {
    main: { light: "#3d671e", dark: "#9ccc65" },
    contrastText: { light: "#ffffff", dark: "#18230e" },
  },
  // Yellow-gold rather than amber, which is the accent colour.
  warning: {
    main: { light: "#6b5d00", dark: "#e8c547" },
    contrastText: { light: "#ffffff", dark: "#231e07" },
  },
  error: {
    main: { light: "#a33028", dark: "#ff958a" },
    contrastText: { light: "#ffffff", dark: "#310c09" },
  },
} as const;

/**
 * Opaque planes of the window; every surface is one of the three.
 *
 * The reading plane gives text the most contrast. Dark shows elevation by lightness and light shows it by shadow, so
 * `overlay` differs from `content` only in dark.
 */
export const SURFACE = {
  content: { light: "#ffffff", dark: "#171717" },
  frame: { light: "#f2f2f2", dark: "#212121" },
  overlay: { light: "#ffffff", dark: "#2e2e2e" },
} as const;

/**
 * Tone of the neutral state fills, which moves a surface toward the text colour in either scheme.
 */
export const STATE_TONE = { light: "#000000", dark: "#ffffff" } as const;

/**
 * Tone of an inset, dark in both schemes because an inset must not look elevated.
 */
export const INSET_TONE: string = "#000000";

/**
 * Shares of the state fills, translucent so they composite over any surface and keep its gradient.
 */
export const STATE = {
  hover: { light: 0.06, dark: 0.07 },
  /** Item the editor has open, distinct from a hovered one. */
  current: { light: 0.1, dark: 0.12 },
  /** Keyboard selection, the strongest neutral state. */
  selected: { light: 0.18, dark: 0.2 },
  /**
   * Inset holding input or a nested listing. Always add a border: on the dark content plane the fill is only ~1.05:1.
   */
  inset: { light: 0.08, dark: 0.3 },
  /** MUI's `selectedOpacity`, which several components apply to an accent rather than to a neutral. */
  accentSelected: { light: 0.12, dark: 0.16 },
  disabledOpacity: 0.38,
} as const;

/**
 * Text colours, neutral like every surface and divider: equal channels, so all hue comes from the gradient.
 *
 * A tinted neutral would cancel the warm gradient and turn the light scheme a muddy grey.
 */
export const TEXT = {
  primary: { light: "#1a1a1a", dark: "#d9d9d9" },
  secondary: { light: "#4a4a4a", dark: "#c4c4c4" },
} as const;

/**
 * Text and accent colours on {@link VIEWPORT}'s backdrop, which is dark in both schemes.
 */
export const VIEWPORT_INK = {
  text: TEXT.secondary.dark,
  accent: ACCENT.primary.main.dark,
} as const;

/**
 * Icon hues of the home screen's groups, picked by hand to stay distinct.
 *
 * They tint icons rather than text, so they need a contrast of 3:1.
 */
export const CATALOG_ACCENT = {
  archives: { light: "#1c982d", dark: "#5d9f4b" },
  configs: { light: "#5343c7", dark: "#a692ff" },
  dialogs: { light: "#b22747", dark: "#f87887" },
  environment: { light: "#986a13", dark: "#e9bd62" },
  gamedata: { light: "#20733d", dark: "#43d37a" },
  gameplay: { light: "#b24422", dark: "#ff875b" },
  level: { light: "#8a5a3b", dark: "#d8a77d" },
  materials: { light: "#77634c", dark: "#cfb18f" },
  particles: { light: "#a53679", dark: "#f07ec3" },
  scripts: { light: "#08778a", dark: "#2bd0df" },
  shaders: { light: "#6548a3", dark: "#b99aea" },
  sounds: { light: "#197f78", dark: "#62cfc6" },
  spawns: { light: "#59730c", dark: "#a4d83b" },
  sprites: { light: "#8934c4", dark: "#d087ff" },
  textures: { light: "#896400", dark: "#f3c53d" },
  translations: { light: "#007b64", dark: "#30d6af" },
  visuals: { light: "#006faa", dark: "#39b8ff" },
} as const;

/**
 * Sizes of empty and other content states; `padding` and `gap` are in theme spacing units.
 */
export const CONTENT_STATE = {
  padding: 3,
  gap: 1,
  iconSize: 40,
  descriptionMaxWidth: 440,
} as const;

export const DIVIDER = {
  light: "#d2d2d2",
  dark: "#434343",
} as const;

/**
 * Shares of white and black in the sheen of a header band.
 */
export const HEADER_HIGHLIGHT = {
  highlight: { light: 0.6, dark: 0.01 },
  shade: { light: 0.05, dark: 0.1 },
  /** Position where the highlight has faded out and the shade begins. */
  fadeAt: "60%",
} as const;

/**
 * Border of a floating surface, which separates it in dark, where a shadow barely shows.
 */
export const OVERLAY_BORDER = {
  light: "#e6e6e6",
  dark: "#3a3a3a",
} as const;

/**
 * Shadows that `creation.ts` spreads across MUI's 25 slots.
 */
export const SHADOW = {
  raised: {
    light: "0 1px 2px rgba(0, 0, 0, 0.06), 0 6px 16px rgba(0, 0, 0, 0.10)",
    dark: "0 1px 2px rgba(0, 0, 0, 0.13)",
  },
  overlay: {
    light: "0 1px 3px rgba(0, 0, 0, 0.05), 0 8px 24px rgba(0, 0, 0, 0.11)",
    dark: "0 1px 3px rgba(0, 0, 0, 0.34), 0 8px 24px rgba(0, 0, 0, 0.44)",
  },
} as const;
