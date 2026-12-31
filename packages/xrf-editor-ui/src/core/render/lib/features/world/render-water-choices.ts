import { formatCentimetres, formatNumber, formatPercent } from "@xrf/format";
import { ERenderWaterMode, RenderWaterMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  toRenderSettings,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import {
  IRenderFeatureSettings,
  TRenderRefractiveWaterSettings,
  TRenderWaterSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats a wave's height in centimetres.
 */
export function formatWaveHeight(height: number): string {
  return formatCentimetres(height, 1);
}

/**
 * Formats the waves' speed in the engine's own units.
 */
export function formatWaveSpeed(speed: number): string {
  return formatNumber(speed, 0);
}

/**
 * Formats a multiple of the engine's value.
 */
export function formatWaterMultiple(multiple: number): string {
  return `${formatNumber(multiple, 2)}×`;
}

/**
 * Formats a strength of the refractive water.
 */
export function formatWaterStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/**
 * Formats the depth the refractive water's edge fades over, in metres.
 */
export function formatWaterBorder(depth: number): string {
  return `${formatNumber(depth, 2)} m`;
}

/**
 * Formats how far the distortion moves the scene behind it, as a percentage of the screen.
 */
export function formatWaterDistortion(distortion: number): string {
  return `${formatNumber(distortion * 100, 1)}%`;
}

/**
 * Options of the water mode.
 */
export const RENDER_WATER_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderWaterMode>> = [
  { label: "Sky reflection", value: ERenderWaterMode.SKY_REFLECTION },
  { label: "Refractive", value: ERenderWaterMode.REFRACTIVE },
  { label: "Flat colour", value: ERenderWaterMode.FLAT_COLOR },
];

/**
 * Returns whether water is off, so its values change nothing.
 */
function isUndrawnWater(water: TRenderWaterSettings): boolean {
  return !water.isEnabled;
}

/**
 * Returns whether water has no waves, reflection or distortion to set: it is off or in a flat colour.
 */
function isStillWater(water: TRenderWaterSettings): boolean {
  return isUndrawnWater(water) || water.mode === ERenderWaterMode.FLAT_COLOR;
}

/**
 * Control declarations of the settings that the water modes share.
 */
export const RENDER_WATER_SETTINGS: TRenderSettings<TRenderWaterSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.water,
  {
    distortion: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Strength",
      format: formatWaterDistortion,
      // Particles and glass distort by the same strength, whatever the water.
      isInert: (water: TRenderWaterSettings) =>
        isUndrawnWater(water) || (water.mode !== ERenderWaterMode.FLAT_COLOR && !water.isDistorted),
      label: "Distortion strength",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.distortion, 0.005),
    },
    refractive: { control: ERenderSettingControl.CUSTOM, label: "Refractive water" },
    isDistorted: {
      control: ERenderSettingControl.CHECKBOX,
      isInert: isStillWater,
      label: "Distortion",
    },
    isEnabled: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Water",
    },
    isSoft: {
      control: ERenderSettingControl.CHECKBOX,
      isInert: isStillWater,
      label: "Soft water",
    },
    mode: {
      control: ERenderSettingControl.CHOICE,
      isEntryDescribed: true,
      label: "Mode",
      options: RENDER_WATER_MODE_OPTIONS,
    },
    reflection: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Sky",
      format: formatWaterMultiple,
      isInert: isStillWater,
      label: "Reflection",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.reflection, 0.05),
    },
    ripple: {
      control: ERenderSettingControl.SLIDER,
      format: formatWaterMultiple,
      isInert: isStillWater,
      label: "Ripple",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.ripple, 0.05),
    },
    waveHeight: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Height",
      format: formatWaveHeight,
      isInert: isStillWater,
      label: "Wave height",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.waveHeight, 0.001),
    },
    waveSpeed: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Speed",
      format: formatWaveSpeed,
      isInert: isStillWater,
      label: "Wave speed",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.water.waveSpeed, 1),
    },
  }
);

/**
 * Creates the slider of a refractive water value, inert in any other water.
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

/**
 * Control declarations of the refractive water's values.
 */
export const RENDER_ENHANCED_WATER_SETTINGS: TRenderSettings<TRenderRefractiveWaterSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.water.refractive,
  {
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
  }
);
