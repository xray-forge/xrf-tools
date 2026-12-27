import { formatNumber } from "@xrf/format";
import {
  ERenderAntialiasing,
  ERenderColorSpace,
  ERenderDlssAvailability,
  ERenderDlssPreset,
  ERenderRayReconstructionPreset,
  ERenderScale,
  ERenderTonemapMode,
  RenderDlssAvailability,
  RenderDlssPreset,
  RenderRayReconstructionPreset,
  RenderScale,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits, toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import {
  IRenderFeatureSettings,
  TRenderUpscalingSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Slider bounds of the upscaled frame's sharpening.
 */
export const RENDER_SHARPENING_LIMITS: IRenderLimits = toRenderLimits(RENDER_FEATURE_SCHEMA.upscaling.sharpening, 0.05);

/**
 * Formats a sharpening strength.
 */
export function formatSharpening(sharpening: number): string {
  return formatNumber(sharpening, 2);
}

const RENDER_SCALE_NAMES: Readonly<Record<RenderScale, string>> = {
  [ERenderScale.NATIVE]: "Native",
  [ERenderScale.ULTRA_QUALITY]: "Ultra quality",
  [ERenderScale.QUALITY]: "Quality",
  [ERenderScale.BALANCED]: "Balanced",
  [ERenderScale.PERFORMANCE]: "Performance",
  [ERenderScale.ULTRA_PERFORMANCE]: "Ultra performance",
};

/**
 * Returns the label of a render scale.
 */
export function describeRenderScale(scale: RenderScale): string {
  return RENDER_SCALE_NAMES[scale];
}

/**
 * Options of the render scale, smallest first and native last.
 */
export const RENDER_SCALE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderScale>> = [...Object.values(ERenderScale)]
  .reverse()
  .map((value: RenderScale) => ({ label: describeRenderScale(value), value }));

const DLSS_UNAVAILABILITY: Readonly<Record<RenderDlssAvailability, Nullable<string>>> = {
  [ERenderDlssAvailability.AVAILABLE]: null,
  [ERenderDlssAvailability.UNBUILT]: "This build has no DLSS.",
  [ERenderDlssAvailability.UNSUPPORTED]: "DLSS needs an NVIDIA RTX GPU and a current driver.",
};

/**
 * Returns why the GPU cannot upscale with DLSS, or null when it can.
 */
export function describeDlssUnavailability(availability: RenderDlssAvailability): Nullable<string> {
  return DLSS_UNAVAILABILITY[availability];
}

const RAY_RECONSTRUCTION_UNAVAILABILITY: Readonly<Record<RenderDlssAvailability, Nullable<string>>> = {
  [ERenderDlssAvailability.AVAILABLE]: null,
  [ERenderDlssAvailability.UNBUILT]: "This build has no DLSS.",
  [ERenderDlssAvailability.UNSUPPORTED]: "Needs an NVIDIA RTX GPU and a driver with DLSS ray reconstruction.",
};

/**
 * Returns why ray reconstruction cannot be turned on, or null when it can.
 *
 * @param availability - Availability of ray reconstruction on the GPU.
 * @param isLinear - Whether the scene holds linear light, as `isRenderSceneLinear` returns.
 */
export function describeRayReconstructionUnavailability(
  availability: RenderDlssAvailability,
  isLinear: boolean
): Nullable<string> {
  return (
    RAY_RECONSTRUCTION_UNAVAILABILITY[availability] ??
    (isLinear ? null : "Needs the Output tonemap or linear lighting: ray reconstruction works on linear light.")
  );
}

/**
 * Returns whether the scene holds linear light, which ray reconstruction needs.
 *
 * Matches the renderer's `RenderViewOptions::is_scene_linear`: the Output tonemap or linear lighting.
 */
export function isRenderSceneLinear(features: IRenderFeatureSettings): boolean {
  return features.tonemap === ERenderTonemapMode.OUTPUT || features.colorSpace === ERenderColorSpace.LINEAR;
}

const RENDER_DLSS_PRESET_NAMES: Readonly<Record<RenderDlssPreset, string>> = {
  [ERenderDlssPreset.DEFAULT]: "Default",
  [ERenderDlssPreset.J]: "J: transformer",
  [ERenderDlssPreset.K]: "K: transformer, best",
  [ERenderDlssPreset.L]: "L: ultra performance",
  [ERenderDlssPreset.M]: "M: performance",
};

/**
 * Options of the DLSS model by letter, short enough for a popover's row.
 */
export const RENDER_DLSS_PRESET_SHORT_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderDlssPreset>> = Object.values(
  ERenderDlssPreset
).map((value: RenderDlssPreset) => ({
  label: value === ERenderDlssPreset.DEFAULT ? "Default" : value.toUpperCase(),
  value,
}));

/**
 * Options of the ray reconstruction model by letter.
 */
export const RENDER_RAY_RECONSTRUCTION_PRESET_OPTIONS: ReadonlyArray<
  IChoiceFormRowOption<RenderRayReconstructionPreset>
> = Object.values(ERenderRayReconstructionPreset).map((value: RenderRayReconstructionPreset) => ({
  label: value === ERenderRayReconstructionPreset.DEFAULT ? "Default" : value.toUpperCase(),
  value,
}));

/**
 * Options of the DLSS model by name.
 */
export const RENDER_DLSS_PRESET_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderDlssPreset>> = Object.values(
  ERenderDlssPreset
).map((value: RenderDlssPreset) => ({ label: RENDER_DLSS_PRESET_NAMES[value], value }));

/**
 * Returns whether a mode other than DLSS resolves the frame, so the DLSS values change nothing.
 */
function isUnresolvedByDlss(features: IRenderFeatureSettings): boolean {
  return features.antialiasing !== ERenderAntialiasing.DLSS;
}

/**
 * Control declarations of the upscaling settings.
 *
 * Each surface disables its own rows for what the declarations do not check: the GPU's support, and a frame drawn at
 * its viewport's size, which sharpening skips.
 */
export const RENDER_UPSCALING_SETTINGS: TRenderSettings<TRenderUpscalingSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.upscaling,
  {
    dlssPreset: {
      control: ERenderSettingControl.CHOICE,
      isInert: (upscaling: TRenderUpscalingSettings, features: IRenderFeatureSettings) =>
        isUnresolvedByDlss(features) || upscaling.isRayReconstructed,
      label: "DLSS model",
      options: RENDER_DLSS_PRESET_OPTIONS,
    },
    isRayReconstructed: {
      control: ERenderSettingControl.CHECKBOX,
      isInert: (_: TRenderUpscalingSettings, features: IRenderFeatureSettings) =>
        isUnresolvedByDlss(features) || !isRenderSceneLinear(features),
      label: "DLSS ray reconstruction",
    },
    rayReconstructionPreset: {
      control: ERenderSettingControl.CHOICE,
      isInert: (upscaling: TRenderUpscalingSettings, features: IRenderFeatureSettings) =>
        isUnresolvedByDlss(features) || !upscaling.isRayReconstructed,
      label: "Ray reconstruction model",
      options: RENDER_RAY_RECONSTRUCTION_PRESET_OPTIONS,
    },
    scale: {
      control: ERenderSettingControl.CHOICE,
      entryLabel: "Quality",
      isSize: true,
      isStacked: true,
      label: "Upscaling quality",
      options: RENDER_SCALE_OPTIONS,
    },
    sharpening: {
      control: ERenderSettingControl.SLIDER,
      format: formatSharpening,
      label: "Sharpening",
      limits: RENDER_SHARPENING_LIMITS,
    },
  }
);
