import { formatCentimetres, formatNumber, formatPercent } from "@xrf/format";
import { ERenderWaterMode, RenderWaterMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import {
  IRenderFeatureSettings,
  TRenderRefractiveWaterSettings,
  TRenderWaterSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/** @returns A wave's height, in centimetres, which is the size the engine's are. */
export function formatWaveHeight(height: number): string {
  return formatCentimetres(height, 1);
}

/** @returns How fast the waves travel, in the engine's own units. */
export function formatWaveSpeed(speed: number): string {
  return formatNumber(speed, 0);
}

/** @returns A multiple of the engine's own value. */
export function formatWaterMultiple(multiple: number): string {
  return `${formatNumber(multiple, 2)}×`;
}

/** @returns One of the refractive water's strengths. */
export function formatWaterStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/** @returns The depth the refractive water's edge fades over. */
export function formatWaterBorder(depth: number): string {
  return `${formatNumber(depth, 2)} m`;
}

/** @returns How far the distortion moves what is behind the water and distorting particles, a share of the screen. */
export function formatWaterDistortion(distortion: number): string {
  return `${formatNumber(distortion * 100, 1)}%`;
}

const RENDER_WATER_MODE_DESCRIPTIONS: Readonly<Record<RenderWaterMode, string>> = {
  [ERenderWaterMode.SKY_REFLECTION]: "Draws the game's rippled water, reflecting the sky.",
  [ERenderWaterMode.REFRACTIVE]:
    "Refracts and clouds what lies under the water by its depth, reflects the scene and softens the shore.",
};

/**
 * @param mode - A water mode.
 * @returns What it does, in a sentence.
 */
export function explainRenderWaterMode(mode: RenderWaterMode): string {
  return RENDER_WATER_MODE_DESCRIPTIONS[mode];
}

/** The water modes, in the order they are offered. */
export const RENDER_WATER_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderWaterMode>> = [
  { label: "Sky reflection", value: ERenderWaterMode.SKY_REFLECTION },
  { label: "Refractive", value: ERenderWaterMode.REFRACTIVE },
];

/** Whether no water is drawn, which none of its values tune. */
function isUndrawnWater(water: TRenderWaterSettings): boolean {
  return !water.isEnabled;
}

/**
 * How each water setting is set, in the settings and the Water popover alike, for the engine's and the refractive water
 * both.
 */
export const RENDER_WATER_SETTINGS: TRenderSettings<TRenderWaterSettings> = {
  distortion: {
    control: ERenderSettingControl.SLIDER,
    entryLabel: "Strength",
    format: formatWaterDistortion,
    isInert: (water: TRenderWaterSettings) => isUndrawnWater(water) || !water.isDistorted,
    label: "Distortion strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.distortion, 0.005),
  },
  refractive: { control: ERenderSettingControl.CUSTOM, label: "Refractive water" },
  isDistorted: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Refracts what is seen through the surface.",
    isInert: isUndrawnWater,
    label: "Distortion",
  },
  isEnabled: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Ripples and sky reflection.",
    label: "Water",
  },
  isSoft: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Fades the water by its depth and lays foam in the shallows. Game setting: r2_soft_water.",
    isInert: isUndrawnWater,
    label: "Soft water",
  },
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderWaterMode,
    isEntryDescribed: true,
    label: "Mode",
    options: RENDER_WATER_MODE_OPTIONS,
  },
  reflection: {
    control: ERenderSettingControl.SLIDER,
    description: "How strongly the water reflects the sky's cube, against the game's.",
    entryLabel: "Sky",
    format: formatWaterMultiple,
    label: "Reflection",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.reflection, 0.05),
  },
  ripple: {
    control: ERenderSettingControl.SLIDER,
    format: formatWaterMultiple,
    label: "Ripple",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.ripple, 0.05),
  },
  waveHeight: {
    control: ERenderSettingControl.SLIDER,
    entryLabel: "Height",
    format: formatWaveHeight,
    label: "Wave height",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.waveHeight, 0.001),
  },
  waveSpeed: {
    control: ERenderSettingControl.SLIDER,
    entryLabel: "Speed",
    format: formatWaveSpeed,
    label: "Wave speed",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.waveSpeed, 1),
  },
};

/**
 * @param label - What it is called.
 * @param limits - Between what it is offered.
 * @param format - How it reads.
 * @returns One of the refractive water's values, which tune nothing of the game's water.
 */
function toRefractiveWaterSlider(
  label: string,
  limits: IRenderLimits,
  format: (value: number) => string
): IRenderSliderSetting<TRenderRefractiveWaterSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    format,
    isInert: (_: TRenderRefractiveWaterSettings, features: IRenderFeatureSettings) =>
      features.water.mode !== ERenderWaterMode.REFRACTIVE,
    label,
    limits,
  };
}

/** How each of the refractive water's values is set, in the Water popover. */
export const RENDER_ENHANCED_WATER_SETTINGS: TRenderSettings<TRenderRefractiveWaterSettings> = {
  blurNoise: toRefractiveWaterSlider(
    "Blur noise",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.blurNoise, 0.05),
    formatWaterStrength
  ),
  calmFlow: toRefractiveWaterSlider(
    "Calm flow",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.calmFlow, 0.05),
    formatPercent
  ),
  caustics: toRefractiveWaterSlider(
    "Caustics",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.caustics, 0.01),
    formatWaterStrength
  ),
  flow: toRefractiveWaterSlider(
    "Flow",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.flow, 0.05),
    formatWaterMultiple
  ),
  parallaxHeight: toRefractiveWaterSlider(
    "Parallax height",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.parallaxHeight, 0.005),
    formatWaveHeight
  ),
  reflectionBlur: {
    ...toRefractiveWaterSlider(
      "Reflection blur",
      toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.reflectionBlur, 0.05),
      formatWaterStrength
    ),
    entryLabel: "Blur",
  },
  reflectivity: toRefractiveWaterSlider(
    "Reflectivity",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.reflectivity, 0.05),
    formatWaterStrength
  ),
  refraction: toRefractiveWaterSlider(
    "Refraction",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.refraction, 0.05),
    formatWaterStrength
  ),
  ripples: toRefractiveWaterSlider(
    "Rain ripples",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.ripples, 0.05),
    formatWaterStrength
  ),
  softBorder: toRefractiveWaterSlider(
    "Soft border",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.softBorder, 0.05),
    formatWaterBorder
  ),
  specular: toRefractiveWaterSlider(
    "Specular",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.specular, 0.1),
    formatWaterStrength
  ),
  turbidity: toRefractiveWaterSlider(
    "Turbidity",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.turbidity, 0.1),
    formatWaterStrength
  ),
  variation: toRefractiveWaterSlider(
    "Variation",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.variation, 0.05),
    formatWaterStrength
  ),
  vibrance: toRefractiveWaterSlider(
    "Vibrance",
    toRenderLimits(RENDER_FEATURE_SCHEMA.water.refractive.vibrance, 0.05),
    formatPercent
  ),
};
