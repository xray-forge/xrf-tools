import {
  BADGE_FONT_SIZE,
  CODE,
  ColorScheme,
  CONTENT_STATE,
  CONTROL,
  DIALOG,
  getGradientImage,
  getHeaderHighlightImage,
  getInsetFill,
  LAYOUT,
  MONOSPACE,
  PANEL,
  POPOVER,
  PROGRESS_DELAY,
  RADIUS,
  TREE,
  VIEWPORT,
  VIEWPORT_INK,
} from "#/theme";
import { Theme } from "#/theme/styles";

/**
 * Formats a length from `tokens.ts` in pixels.
 */
function px(value: number): string {
  return `${value}px`;
}

/**
 * Returns the CSS variables that do not depend on the colour scheme.
 *
 * @param theme - Application theme, which owns the spacing unit.
 * @returns Custom property names mapped to their CSS values.
 */
export function getThemeVariables(theme: Theme) {
  return {
    "--xrf-badge-font-size": BADGE_FONT_SIZE,
    "--xrf-checkerboard-dark": VIEWPORT.checkerboardDark,
    "--xrf-checkerboard-light": VIEWPORT.checkerboardLight,
    "--xrf-checkerboard-square": px(VIEWPORT.checkerboardSquare),
    "--xrf-code-leading": String(CODE.lineHeightRatio),
    "--xrf-code-line-height": px(CODE.lineHeight),
    "--xrf-content-state-gap": theme.spacing(CONTENT_STATE.gap),
    "--xrf-content-state-description": px(CONTENT_STATE.descriptionMaxWidth),
    "--xrf-content-state-icon": px(CONTENT_STATE.iconSize),
    "--xrf-content-state-padding": theme.spacing(CONTENT_STATE.padding),
    "--xrf-editor-action-icon": px(CONTROL.editorActionIconSize),
    "--xrf-editor-action-size": px(CONTROL.editorActionSize),
    "--xrf-dialog-max-height": DIALOG.maxHeight,
    "--xrf-dialog-padding-x": theme.spacing(DIALOG.paddingX),
    "--xrf-header-height": px(LAYOUT.headerHeight),
    "--xrf-monospace-family": MONOSPACE.fontFamily,
    "--xrf-panel-action-icon": px(PANEL.actionIconSize),
    "--xrf-panel-content-padding": theme.spacing(PANEL.contentPadding),
    "--xrf-panel-line-height": String(PANEL.contentLineHeight),
    "--xrf-panel-property-gap": theme.spacing(PANEL.propertyValueGap),
    "--xrf-panel-property-padding": theme.spacing(PANEL.propertyPaddingY),
    "--xrf-panel-section-gap": theme.spacing(PANEL.sectionContentGap),
    "--xrf-panel-section-padding": theme.spacing(PANEL.sectionPaddingY),
    "--xrf-popover-label-width": px(POPOVER.labelWidth),
    "--xrf-popover-readout-width": px(POPOVER.readoutWidth),
    "--xrf-popover-wide-width": px(POPOVER.wideWidth),
    "--xrf-popover-width": px(POPOVER.width),
    "--xrf-radius-control": px(RADIUS.sm),
    "--xrf-progress-delay": `${PROGRESS_DELAY.normal}ms`,
    "--xrf-progress-delay-short": `${PROGRESS_DELAY.short}ms`,
    "--xrf-radius-surface": px(RADIUS.md),
    "--xrf-rail-button-size": px(LAYOUT.railButtonSize),
    "--xrf-rail-width": px(LAYOUT.railWidth),
    "--xrf-reading-column": px(LAYOUT.readingColumnWidth),
    "--xrf-reading-label": px(LAYOUT.readingLabelWidth),
    "--xrf-status-bar-height": px(LAYOUT.statusBarHeight),
    "--xrf-title-bar-height": px(LAYOUT.titleBarHeight),
    "--xrf-toolbar-slider-width": px(LAYOUT.toolbarSliderWidth),
    "--xrf-tree-icon-gap": px(TREE.iconGap),
    "--xrf-tree-icon-size": px(TREE.iconSize),
    "--xrf-tree-icon-width": px(TREE.iconWidth),
    "--xrf-tree-row-height": px(TREE.rowHeight),
    "--xrf-viewport-accent": VIEWPORT_INK.accent,
    "--xrf-viewport-backdrop": VIEWPORT.backdrop,
    "--xrf-viewport-backdrop-grey": VIEWPORT.backdropGrey,
    "--xrf-viewport-text": VIEWPORT_INK.text,
  } as const;
}

/**
 * Returns the CSS variables that differ per colour scheme.
 *
 * @param scheme - Colour scheme of the values.
 * @returns Custom property names mapped to their CSS values.
 */
export function getSchemeVariables(scheme: ColorScheme) {
  return {
    "--xrf-header-highlight": getHeaderHighlightImage(scheme),
    "--xrf-gradient": getGradientImage(scheme),
    "--xrf-inset": getInsetFill(scheme),
  } as const;
}
