import { formatNumber } from "@xrf/format";
import { ERenderColorSpace } from "@xrf/ipc/types/xrf-renderer-contract";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import {
  IRenderFeatureSettings,
  TRenderGradingSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats a grading factor to two decimals.
 */
export function formatGrading(value: number): string {
  return formatNumber(value, 2);
}

/**
 * Returns whether lighting is in gamma, which the look's corrections grade instead.
 */
function isGammaLight(_: TRenderGradingSettings, features: IRenderFeatureSettings): boolean {
  return features.colorSpace !== ERenderColorSpace.LINEAR;
}

/**
 * Control declarations of linear lighting's grading.
 */
export const RENDER_GRADING_SETTINGS: TRenderSettings<TRenderGradingSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.grading,
  {
    contrast: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Contrast",
      format: formatGrading,
      isInert: isGammaLight,
      label: "Display contrast",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grading.contrast, 0.01),
    },
    saturation: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Saturation",
      format: formatGrading,
      isInert: isGammaLight,
      label: "Display saturation",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grading.saturation, 0.01),
    },
  }
);
