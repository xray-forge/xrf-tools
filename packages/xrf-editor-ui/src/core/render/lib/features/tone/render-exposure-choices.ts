import { formatNumber, formatPercent } from "@xrf/format";
import { ERenderColorSpace, ERenderTonemapMode, RenderTonemapMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  toRenderSettings,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
import { isAnchoredLight } from "@/core/render/lib/features/tone/render-light-level-choices";
import {
  IRenderFeatureSettings,
  TRenderExposureSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Formats stops of exposure compensation, signed, to one decimal.
 */
export function formatStops(stops: number): string {
  return `${stops > 0 ? "+" : ""}${formatNumber(stops, 1)} EV`;
}

/**
 * Formats the middle gray, amount or adaptation speed to two decimals.
 */
export function formatExposure(value: number): string {
  return formatNumber(value, 2);
}

/**
 * Formats the lowest luminance the meter reads to four decimals.
 */
export function formatLowLuminance(luminance: number): string {
  return formatNumber(luminance, 4);
}

/**
 * Formats the sky's share of the brightening as a percentage.
 */
export function formatSkyAdaptation(share: number): string {
  return formatPercent(share);
}

/**
 * Options of the tonemap mode.
 */
export const RENDER_TONEMAP_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTonemapMode>> = [
  { label: "At combine", value: ERenderTonemapMode.COMBINE },
  { label: "At output", value: ERenderTonemapMode.OUTPUT },
];

/**
 * Returns whether lighting is linear, which meters by a histogram and ignores the engine meter's values.
 */
function isPhysicalLight(_: TRenderExposureSettings, features: IRenderFeatureSettings): boolean {
  return features.colorSpace === ERenderColorSpace.LINEAR;
}

/**
 * Creates the slider of an engine meter value, inert unless the exposure adapts in gamma lighting.
 *
 * @param label - Name of the value.
 * @param limits - Bounds of the console variable.
 * @param format - Formats the value with its unit.
 */
function toMeterSlider(
  label: string,
  limits: IRenderLimits,
  format: (value: number) => string
): IRenderSliderSetting<TRenderExposureSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    format,
    isInert: (exposure: TRenderExposureSettings, features: IRenderFeatureSettings) =>
      !exposure.isEnabled || isPhysicalLight(exposure, features),
    label,
    limits,
  };
}

/**
 * Control declarations of the exposure settings, which also edit the look's values.
 */
export const RENDER_EXPOSURE_SETTINGS: TRenderSettings<TRenderExposureSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.exposure,
  {
    adaptation: toMeterSlider(
      "Adaptation speed",
      toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.adaptation, 0.01),
      formatExposure
    ),
    amount: toMeterSlider("Strength", toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.amount, 0.05), formatExposure),
    compensation: {
      control: ERenderSettingControl.SLIDER,
      format: formatStops,
      isInert: (exposure: TRenderExposureSettings, features: IRenderFeatureSettings) =>
        !isPhysicalLight(exposure, features),
      label: "Compensation",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.compensation, 0.1),
    },
    isEnabled: {
      control: ERenderSettingControl.CHECKBOX,
      isEntryDescribed: true,
      label: "Auto exposure",
    },
    lowLuminance: toMeterSlider(
      "Luminance floor",
      toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.lowLuminance, 0.0001),
      formatLowLuminance
    ),
    middleGray: toMeterSlider(
      "Middle gray",
      toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.middleGray, 0.05),
      formatExposure
    ),
    skyAdaptation: {
      control: ERenderSettingControl.SLIDER,
      format: formatSkyAdaptation,
      isInert: (exposure: TRenderExposureSettings, features: IRenderFeatureSettings) =>
        !exposure.isEnabled || !isAnchoredLight(features),
      label: "Sky adaptation",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.skyAdaptation, 0.05),
    },
  }
);
