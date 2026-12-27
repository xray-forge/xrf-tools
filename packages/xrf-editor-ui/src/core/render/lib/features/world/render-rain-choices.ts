import { formatPercent } from "@xrf/format";
import { ERenderRainDropsMode, ERenderRainMode } from "@xrf/ipc/types/xrf-renderer-contract";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { formatGrassRadius } from "@/core/render/lib/features/world/render-grass-choices";
import { TRenderRainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats a rain strength as a percentage.
 */
export function formatRainShare(share: number): string {
  return formatPercent(share);
}

/**
 * Formats how fast the level wets, as a multiple of the game's pace.
 */
export function formatRainPace(pace: number): string {
  return `×${Math.round(pace)}`;
}

/**
 * Returns whether rain falls as the game's streaks, so the refractive drop values change nothing.
 */
function isEngineRain(rain: TRenderRainSettings): boolean {
  return rain.drops !== ERenderRainDropsMode.REFRACTIVE_DROPS;
}

/**
 * Returns whether no puddles gather, so their values change nothing.
 */
function isUnpuddled(rain: TRenderRainSettings): boolean {
  return rain.mode !== ERenderRainMode.PUDDLES;
}

/**
 * Control declarations of the rain settings.
 */
export const RENDER_RAIN_SETTINGS: TRenderSettings<TRenderRainSettings> = toRenderSettings(RENDER_FEATURE_SCHEMA.rain, {
  distance: {
    control: ERenderSettingControl.SLIDER,
    format: formatGrassRadius,
    isInert: isUnpuddled,
    label: "Distance",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.distance, 10),
  },
  dropSquare: {
    control: ERenderSettingControl.SLIDER,
    format: formatGrassRadius,
    isInert: isEngineRain,
    label: "Drop area",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.dropSquare, 1),
  },
  // Drawn by its own toggle, which turns on the refractive drops and describes the drops in use.
  drops: {
    control: ERenderSettingControl.CUSTOM,
    label: "Refracting drops",
  },
  isReliefFlooded: {
    control: ERenderSettingControl.CHECKBOX,
    isEntryDescribed: true,
    isInert: isUnpuddled,
    label: "Fill the relief",
  },
  // Drawn by the puddles' toggle, which describes the mode in use.
  mode: {
    control: ERenderSettingControl.CUSTOM,
    label: "Puddles",
  },
  pace: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainPace,
    label: "Wetting pace",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.pace, 1),
  },
  puddles: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Amount",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.puddles, 0.05),
  },
  reflectivity: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Reflectivity",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.reflectivity, 0.05),
  },
  ringDistance: {
    control: ERenderSettingControl.SLIDER,
    format: formatGrassRadius,
    isInert: isEngineRain,
    label: "Ring distance",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringDistance, 5),
  },
  ringSize: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainShare,
    isInert: isEngineRain,
    label: "Ring size",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringSize, 0.05),
  },
  ringStrength: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainShare,
    isInert: isEngineRain,
    label: "Ring strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringStrength, 0.05),
  },
  ripples: {
    control: ERenderSettingControl.SLIDER,
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Ripples",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ripples, 0.05),
  },
});
