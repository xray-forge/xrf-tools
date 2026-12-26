import { clamp } from "@xrf/math";
import { useWindowWidth } from "@xrf/react/window-width";
import { Nullable } from "@xrf/types";
import { PANEL } from "@xrf/ui/theme";
import { useCallback } from "react";

import { clampPanelWidth } from "@/core/shell/panels/panel-width";
import { TShellPanelSide } from "@/core/shell/panels/shell-panel";
import { getPanelWidthStorageKey, IStoredValueCodec, textCodec, useStoredValue } from "@/core/storage";

const PREFERRED_WIDTH_CODEC: IStoredValueCodec<number> = textCodec(readPreferredWidth);

/**
 * Reads the stored width, clamped to the fixed bounds but not to the current window's budget.
 */
function readPreferredWidth(stored: Nullable<string>): number {
  const parsed: number = stored === null ? NaN : Number(stored);

  return Number.isFinite(parsed) ? clamp(parsed, PANEL.minWidth, PANEL.maxWidth) : PANEL.defaultWidth;
}

export interface IPanelWidth {
  width: number;
  onResize: (width: number) => void;
}

/**
 * Manages the width of the panel on one side of the frame.
 *
 * @param side - Side of the frame.
 * @param openCount - Number of open panels sharing the window's budget.
 * @returns The width to draw and the resize callback.
 */
export function usePanelWidth(side: TShellPanelSide, openCount: number): IPanelWidth {
  const windowWidth: number = useWindowWidth();

  const [preferred, setPreferred] = useStoredValue<number>(getPanelWidthStorageKey(side), PREFERRED_WIDTH_CODEC);

  const onResize = useCallback(
    (next: number) => setPreferred(clampPanelWidth(next, windowWidth, openCount)),
    [openCount, setPreferred, windowWidth]
  );

  return { onResize, width: clampPanelWidth(preferred, windowWidth, openCount) };
}
