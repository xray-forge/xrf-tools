import { formatCount, formatNumber, formatPercent } from "@xrf/format";
import {
  ERenderAntialiasing,
  ERenderReflectionMode,
  ERenderReflectionProbeResolution,
  ERenderWaterMode,
  RenderReflectionProbeResolution,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { RENDER_TRACE_SIZE_OPTIONS } from "@/core/render/lib/features/tracing/render-trace-size-choices";
import {
  IRenderFeatureSettings,
  TRenderReflectionSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_REFLECTION_PROBE_RESOLUTION_NAMES: Readonly<Record<RenderReflectionProbeResolution, string>> = {
  [ERenderReflectionProbeResolution.R256]: "256",
  [ERenderReflectionProbeResolution.R512]: "512",
  [ERenderReflectionProbeResolution.R1024]: "1024",
};

/**
 * Options of the reflection probe's size, coarsest first.
 */
export const RENDER_REFLECTION_PROBE_RESOLUTION_OPTIONS: ReadonlyArray<
  IChoiceFormRowOption<RenderReflectionProbeResolution>
> = Object.values(ERenderReflectionProbeResolution).map((value: RenderReflectionProbeResolution) => ({
  label: RENDER_REFLECTION_PROBE_RESOLUTION_NAMES[value],
  value,
}));

/**
 * Formats the scale of a surface's reflection as a percentage.
 */
export function formatReflectionIntensity(intensity: number): string {
  return formatPercent(intensity);
}

/**
 * Formats the length of a ray in metres.
 */
export function formatReflectionDistance(distance: number): string {
  return `${formatNumber(distance, 0)} m`;
}

/**
 * Formats how far the sky's highlights are expanded, as a multiple.
 */
export function formatReflectionSkyGain(gain: number): string {
  return `${formatNumber(gain, 2)}×`;
}

/**
 * Formats how many frames a pixel the screen misses waits to be traced again; the row names the unit.
 */
export function formatReflectionTraceInterval(interval: number): string {
  return formatCount(Math.max(1, interval));
}

/**
 * Formats the roughness past which a surface is not traced.
 */
export function formatReflectionTraceRoughness(roughness: number): string {
  return formatNumber(roughness, 2);
}

/**
 * Returns whether surfaces reflect the sky's cube alone, so the tracing values change nothing.
 */
function isEngineReflection(reflections: TRenderReflectionSettings): boolean {
  return reflections.mode !== ERenderReflectionMode.SCREEN_SPACE;
}

/**
 * Returns whether ray reconstruction is requested, which traces every pixel each frame.
 */
function isRayReconstructionAsked(features: IRenderFeatureSettings): boolean {
  return features.antialiasing === ERenderAntialiasing.DLSS && features.upscaling.isRayReconstructed;
}

/**
 * Control declarations of the reflection settings.
 *
 * Ray reconstruction and tracing also depend on the GPU and the drawn frame, which the popover checks itself.
 */
export const RENDER_REFLECTION_SETTINGS: TRenderSettings<TRenderReflectionSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.reflections,
  {
    distance: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionDistance,
      isInert: isEngineReflection,
      label: "Distance",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.distance, 5),
    },
    intensity: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionIntensity,
      isInert: isEngineReflection,
      label: "Intensity",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.intensity, 0.05),
    },
    isDryTraced: {
      control: ERenderSettingControl.CHECKBOX,
      isEntryDescribed: true,
      isInert: isEngineReflection,
      label: "Trace dry surfaces",
    },
    isRayBudgeted: {
      control: ERenderSettingControl.CHECKBOX,
      isEntryDescribed: true,
      isInert: isEngineReflection,
      label: "Ray budgets",
    },
    isTraced: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Ray-traced reflections",
    },
    isWaterFullyTraced: {
      control: ERenderSettingControl.CHECKBOX,
      isInert: (reflections: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        !reflections.isTraced || features.water.mode !== ERenderWaterMode.REFRACTIVE || !reflections.isWaterReflected,
      label: "Trace all water",
    },
    isWaterReflected: {
      control: ERenderSettingControl.CHECKBOX,
      isInert: (_: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        features.water.mode !== ERenderWaterMode.REFRACTIVE,
      label: "Water reflects the screen",
      note: (_: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        features.water.mode === ERenderWaterMode.REFRACTIVE ? undefined : "Set the water to Refractive to use it.",
    },
    // Drawn by its own toggle, which describes the mode in use.
    mode: {
      control: ERenderSettingControl.CUSTOM,
      label: "Screen-space reflections",
    },
    probe: {
      control: ERenderSettingControl.CHOICE,
      isInert: isEngineReflection,
      isSize: true,
      label: "Reflection probe",
      options: RENDER_REFLECTION_PROBE_RESOLUTION_OPTIONS,
    },
    reach: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionDistance,
      isInert: isEngineReflection,
      label: "Wet reach",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.reach, 25),
    },
    skyGain: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionSkyGain,
      isInert: isEngineReflection,
      label: "Sky light",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.skyGain, 0.05),
    },
    steps: {
      control: ERenderSettingControl.SLIDER,
      format: formatCount,
      isInert: isEngineReflection,
      label: "Steps",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.steps, 8),
    },
    traceInterval: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionTraceInterval,
      isInert: (reflections: TRenderReflectionSettings) => !reflections.isTraced,
      label: "Frames per trace",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.traceInterval, 1),
      note: (_: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        isRayReconstructionAsked(features) ? "Under ray reconstruction the surfaces trace every frame." : undefined,
    },
    traceRoughness: {
      control: ERenderSettingControl.SLIDER,
      format: formatReflectionTraceRoughness,
      isInert: isEngineReflection,
      label: "Trace roughness",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.traceRoughness, 0.05),
    },
    traceSize: {
      control: ERenderSettingControl.CHOICE,
      isInert: (reflections: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        isEngineReflection(reflections) || isRayReconstructionAsked(features),
      isSize: true,
      label: "Trace size",
      note: (_: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        isRayReconstructionAsked(features)
          ? "Ray reconstruction traces every pixel at full size each frame."
          : undefined,
      options: RENDER_TRACE_SIZE_OPTIONS,
    },
    waterSteps: {
      control: ERenderSettingControl.SLIDER,
      format: formatCount,
      isInert: (reflections: TRenderReflectionSettings, features: IRenderFeatureSettings) =>
        features.water.mode !== ERenderWaterMode.REFRACTIVE || !reflections.isWaterReflected,
      label: "March steps",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.reflections.waterSteps, 4),
    },
  }
);
