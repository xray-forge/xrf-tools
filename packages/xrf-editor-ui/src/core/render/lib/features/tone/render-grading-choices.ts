import { formatNumber } from "@xrf/format";
import { ERenderColorSpace } from "@xrf/ipc/types/xrf-renderer-contract";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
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
export const RENDER_GRADING_SETTINGS: TRenderSettings<TRenderGradingSettings> = {
  contrast: {
    control: ERenderSettingControl.SLIDER,
    description: "Stops of linear lighting's frame about middle grey, raised before its display transform.",
    entryLabel: "Contrast",
    format: formatGrading,
    isInert: isGammaLight,
    label: "Display contrast",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grading.contrast, 0.01),
  },
  saturation: {
    control: ERenderSettingControl.SLIDER,
    description: "How far linear lighting's frame is taken from grey before its display transform.",
    entryLabel: "Saturation",
    format: formatGrading,
    isInert: isGammaLight,
    label: "Display saturation",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.grading.saturation, 0.01),
  },
};
