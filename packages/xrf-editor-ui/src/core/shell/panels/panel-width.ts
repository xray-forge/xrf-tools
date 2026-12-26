import { PANEL } from "@xrf/ui/theme";

/**
 * Resolves the width a panel is drawn at, in CSS pixels.
 *
 * @param preferred - Width the user chose, kept even when the window is too narrow for it.
 * @param windowWidth - Viewport width.
 * @param openCount - Number of open panels sharing the window's budget.
 * @returns The width, within the panel's share of the budget but never below the minimum.
 */
export function clampPanelWidth(preferred: number, windowWidth: number, openCount: number): number {
  const share: number = (windowWidth * PANEL.maxWidthRatio) / Math.max(1, openCount);

  return Math.max(PANEL.minWidth, Math.min(PANEL.maxWidth, share, preferred));
}
