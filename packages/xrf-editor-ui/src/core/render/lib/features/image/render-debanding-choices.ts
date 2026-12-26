import { ERenderDebandingMode, RenderDebandingMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderDebandingSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

const RENDER_DEBANDING_MODE_DESCRIPTIONS: Readonly<Record<RenderDebandingMode, string>> = {
  [ERenderDebandingMode.OFF]: "Draws the sky as the game does.",
  [ERenderDebandingMode.SMOOTHED]:
    "Smooths the sky's colour bands, averaging each texel of its textures with neighbours less than a band apart.",
};

/**
 * Describes a sky debanding mode.
 */
export function explainRenderDebandingMode(mode: RenderDebandingMode): string {
  return RENDER_DEBANDING_MODE_DESCRIPTIONS[mode];
}

/**
 * Control declarations of the sky debanding settings.
 */
export const RENDER_DEBANDING_SETTINGS: TRenderSettings<TRenderDebandingSettings> = {
  // Drawn by its own toggle, which turns on the smoothed mode and describes the mode in use.
  mode: {
    control: ERenderSettingControl.CUSTOM,
    label: "Debanding",
  },
};
