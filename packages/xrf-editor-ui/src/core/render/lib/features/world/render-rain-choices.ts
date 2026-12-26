import { formatPercent } from "@xrf/format";
import {
  ERenderRainDropsMode,
  ERenderRainMode,
  RenderRainDropsMode,
  RenderRainMode,
} from "@xrf/ipc/types/xrf-renderer-contract";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { formatGrassRadius } from "@/core/render/lib/features/world/render-grass-choices";
import { TRenderRainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_RAIN_MODE_DESCRIPTIONS: Readonly<Record<RenderRainMode, string>> = {
  [ERenderRainMode.WET_SURFACES]: "Wets surfaces as the game does: splashes and running water near the camera.",
  [ERenderRainMode.PUDDLES]:
    "Gathers puddles on flat, low ground over the game's wetting, filling with the rain and draining after.",
};

const RENDER_RAIN_DROPS_MODE_DESCRIPTIONS: Readonly<Record<RenderRainDropsMode, string>> = {
  [ERenderRainDropsMode.STREAKS]: "Draws the game's rain streaks, tinted by the weather's rain colour.",
  [ERenderRainDropsMode.REFRACTIVE_DROPS]:
    "Draws thin drops that bend the scene behind them and catch its light, and splashes that bend the ground.",
};

/**
 * Describes a rain mode.
 */
export function explainRenderRainMode(mode: RenderRainMode): string {
  return RENDER_RAIN_MODE_DESCRIPTIONS[mode];
}

/**
 * Describes a falling rain mode.
 */
export function explainRenderRainDropsMode(mode: RenderRainDropsMode): string {
  return RENDER_RAIN_DROPS_MODE_DESCRIPTIONS[mode];
}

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
export const RENDER_RAIN_SETTINGS: TRenderSettings<TRenderRainSettings> = {
  distance: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres out to which puddles are drawn, fading over the last sixth.",
    format: formatGrassRadius,
    isInert: isUnpuddled,
    label: "Distance",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.distance, 10),
  },
  dropSquare: {
    control: ERenderSettingControl.SLIDER,
    description:
      "Metres across the square about the camera raindrops fall over; past 15 m they thin out with distance.",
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
    description: "Water fills the ground's hollows first where the parallax occlusion marches it.",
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
    description: "How many times the game's own pace the level wets, dries, and fills and drains its puddles at.",
    format: formatRainPace,
    label: "Wetting pace",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.pace, 1),
  },
  puddles: {
    control: ERenderSettingControl.SLIDER,
    description: "How many of the level's puddle sites hold water: about seven in ten at 100%.",
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Amount",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.puddles, 0.05),
  },
  reflectivity: {
    control: ERenderSettingControl.SLIDER,
    description: "How much of a reflection a puddle takes at most.",
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Reflectivity",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.reflectivity, 0.05),
  },
  ringDistance: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres out to which raindrops leave rings on water and puddles, with puddles on.",
    format: formatGrassRadius,
    isInert: isEngineRain,
    label: "Ring distance",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringDistance, 5),
  },
  ringSize: {
    control: ERenderSettingControl.SLIDER,
    description: "How wide raindrops' rings spread and how long their waves are, of their designed size.",
    format: formatRainShare,
    isInert: isEngineRain,
    label: "Ring size",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringSize, 0.05),
  },
  ringStrength: {
    control: ERenderSettingControl.SLIDER,
    description: "How strongly raindrops' rings ripple water and puddles, of their designed strength.",
    format: formatRainShare,
    isInert: isEngineRain,
    label: "Ring strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ringStrength, 0.05),
  },
  ripples: {
    control: ERenderSettingControl.SLIDER,
    description: "How strongly raindrops ripple wet surfaces and puddles.",
    format: formatRainShare,
    isInert: isUnpuddled,
    label: "Ripples",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.rain.ripples, 0.05),
  },
};
