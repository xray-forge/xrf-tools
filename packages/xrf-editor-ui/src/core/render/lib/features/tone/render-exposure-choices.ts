import { formatNumber } from "@xrf/format";
import { ERenderColorSpace, ERenderTonemapMode, RenderTonemapMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import {
  ERenderSettingControl,
  IRenderSliderSetting,
  TRenderSettings,
} from "@/core/render/lib/features/render-setting";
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

const RENDER_TONEMAP_MODE_DESCRIPTIONS: Readonly<Record<RenderTonemapMode, string>> = {
  [ERenderTonemapMode.COMBINE]: "Tonemaps what each pass draws, as the game does.",
  [ERenderTonemapMode.OUTPUT]:
    "Keeps the frame in linear light until it is shown, so blends mix as light does and upscalers get their input.",
};

/**
 * Describes a tonemap mode.
 */
export function explainRenderTonemapMode(mode: RenderTonemapMode): string {
  return RENDER_TONEMAP_MODE_DESCRIPTIONS[mode];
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
 * @param description - Effect of the value and its console variable.
 * @param limits - Bounds of the console variable.
 * @param format - Formats the value with its unit.
 */
function toMeterSlider(
  label: string,
  description: string,
  limits: IRenderLimits,
  format: (value: number) => string
): IRenderSliderSetting<TRenderExposureSettings> {
  return {
    control: ERenderSettingControl.SLIDER,
    description,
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
export const RENDER_EXPOSURE_SETTINGS: TRenderSettings<TRenderExposureSettings> = {
  adaptation: toMeterSlider(
    "Adaptation speed",
    "How quickly the exposure follows the frame. Game setting: r2_tonemap_adaptation.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.adaptation, 0.01),
    formatExposure
  ),
  amount: toMeterSlider(
    "Strength",
    "Share of the adaptation applied. Game setting: r2_tonemap_amount.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.amount, 0.05),
    formatExposure
  ),
  compensation: {
    control: ERenderSettingControl.SLIDER,
    description: "Stops linear lighting's exposure lifts the frame over the level it meters it at, or lowers it.",
    format: formatStops,
    isInert: (exposure: TRenderExposureSettings, features: IRenderFeatureSettings) =>
      !isPhysicalLight(exposure, features),
    label: "Compensation",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.compensation, 0.1),
  },
  isEnabled: {
    control: ERenderSettingControl.CHECKBOX,
    description:
      "Adapts brightness to the frame's average luminance. Off, the engine's fixed daylight exposure is used, or the " +
      "compensation under linear lighting. Game setting: r2_tonemap.",
    isEntryDescribed: true,
    label: "Auto exposure",
  },
  lowLuminance: toMeterSlider(
    "Luminance floor",
    "Lowest luminance the meter reads. Game setting: r2_tonemap_lowlum.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.lowLuminance, 0.0001),
    formatLowLuminance
  ),
  middleGray: toMeterSlider(
    "Middle gray",
    "Target luminance. Game setting: r2_tonemap_middlegray.",
    toRenderLimits(RENDER_FEATURE_SCHEMA.exposure.middleGray, 0.05),
    formatExposure
  ),
};
