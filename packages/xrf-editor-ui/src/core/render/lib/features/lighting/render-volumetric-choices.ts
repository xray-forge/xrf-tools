import { formatNumber } from "@xrf/format";
import { ERenderVolumetricMode, RenderVolumetricMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderVolumetricSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_VOLUMETRIC_MODE_DESCRIPTIONS: Readonly<Record<RenderVolumetricMode, string>> = {
  [ERenderVolumetricMode.SHAFTS]:
    "Draws the game's shafts: the sun's marched along each pixel's ray, the shadowed lights' apart.",
  [ERenderVolumetricMode.FROXELS]:
    "Scatters the sun and every light through their shadows in one volume along the view, in place of the shafts.",
};

/**
 * Describes a volumetric lighting mode.
 */
export function explainRenderVolumetricMode(mode: RenderVolumetricMode): string {
  return RENDER_VOLUMETRIC_MODE_DESCRIPTIONS[mode];
}

/**
 * Options of the volumetric lighting mode.
 */
export const RENDER_VOLUMETRIC_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderVolumetricMode>> = [
  { label: "Light shafts", value: ERenderVolumetricMode.SHAFTS },
  { label: "Froxel volume", value: ERenderVolumetricMode.FROXELS },
];

/**
 * Formats the intensity or anisotropy of the froxel volume.
 */
export function formatVolumetricStrength(strength: number): string {
  return formatNumber(strength, 2);
}

/**
 * Formats the reach of the froxel volume along the view, in metres.
 */
export function formatVolumetricDistance(distance: number): string {
  return `${formatNumber(distance, 0)} m`;
}

/**
 * Returns whether the game's shafts are drawn, so the froxel values change nothing.
 */
function isEngineVolumetric(volumetric: TRenderVolumetricSettings): boolean {
  return volumetric.mode === ERenderVolumetricMode.SHAFTS;
}

/**
 * Control declarations of the volumetric lighting settings.
 */
export const RENDER_VOLUMETRIC_SETTINGS: TRenderSettings<TRenderVolumetricSettings> = {
  anisotropy: {
    control: ERenderSettingControl.SLIDER,
    description: "How far scattered light keeps the way it was going: 0 scatters it every way alike.",
    format: formatVolumetricStrength,
    isInert: isEngineVolumetric,
    label: "Anisotropy",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.volumetric.anisotropy, 0.05),
  },
  distance: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres along the view the volume reaches.",
    format: formatVolumetricDistance,
    isInert: isEngineVolumetric,
    label: "Distance",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.volumetric.distance, 5),
  },
  intensity: {
    control: ERenderSettingControl.SLIDER,
    description: "How strongly the volume scatters: 1 as designed.",
    format: formatVolumetricStrength,
    isInert: isEngineVolumetric,
    label: "Intensity",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.volumetric.intensity, 0.05),
  },
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderVolumetricMode,
    label: "Mode",
    options: RENDER_VOLUMETRIC_MODE_OPTIONS,
  },
};
