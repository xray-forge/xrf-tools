import { formatNumber, formatPercent } from "@xrf/format";
import { ERenderFogColour, ERenderFogMode, RenderFogColour, RenderFogMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { isAnchoredLight } from "@/core/render/lib/features/tone/render-light-level-choices";
import { IRenderFeatureSettings, TRenderFogSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

/**
 * Options of the fog mode.
 */
export const RENDER_FOG_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderFogMode>> = [
  { label: "Distance", value: ERenderFogMode.DISTANCE },
  { label: "Height fog", value: ERenderFogMode.HEIGHT },
];

/**
 * Options of the fog colour.
 */
export const RENDER_FOG_COLOUR_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderFogColour>> = [
  { label: "Weather", value: ERenderFogColour.WEATHER },
  { label: "Blend", value: ERenderFogColour.BLEND },
  { label: "Sky", value: ERenderFogColour.SKY },
];

/**
 * Formats the height the fog rises over, either side of the world's zero, in metres.
 */
export function formatFogHeight(height: number): string {
  return `${formatNumber(height, 1)} m`;
}

/**
 * Formats the density the height fog adds, as a percentage of the distance fog.
 */
export function formatFogDensity(density: number): string {
  return `+${formatPercent(density)}`;
}

/**
 * Formats the fog share past which surfaces fade into the sky, or "Engine" for the engine's fade.
 */
export function formatFogSkyFade(share: number): string {
  return share > 0 ? `${Math.round(share * 100)}% fog` : "Engine";
}

/**
 * Formats the height fog's sun colour or scattering as a percentage.
 */
export function formatFogShare(share: number): string {
  return formatPercent(share);
}

/**
 * Returns whether only the weather's distance fog is drawn, so the height fog values change nothing.
 */
function isEngineFog(fog: TRenderFogSettings): boolean {
  return fog.mode === ERenderFogMode.DISTANCE;
}

/**
 * Control declarations of the fog settings.
 */
export const RENDER_FOG_SETTINGS: TRenderSettings<TRenderFogSettings> = toRenderSettings(RENDER_FEATURE_SCHEMA.fog, {
  colour: {
    control: ERenderSettingControl.CHOICE,
    isEntryDescribed: true,
    label: "Colour",
    note: (_: TRenderFogSettings, features: IRenderFeatureSettings) =>
      isAnchoredLight(features) ? undefined : "The current light level does not use it.",
    options: RENDER_FOG_COLOUR_OPTIONS,
  },
  density: {
    control: ERenderSettingControl.SLIDER,
    format: formatFogDensity,
    isInert: isEngineFog,
    label: "Density",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.density, 0.1),
  },
  height: {
    control: ERenderSettingControl.SLIDER,
    format: formatFogHeight,
    isInert: isEngineFog,
    label: "Height",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.height, 0.5),
  },
  mode: {
    control: ERenderSettingControl.CHOICE,
    isEntryDescribed: true,
    label: "Mode",
    options: RENDER_FOG_MODE_OPTIONS,
  },
  scattering: {
    control: ERenderSettingControl.SLIDER,
    format: formatFogShare,
    isInert: isEngineFog,
    label: "Scattering",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.scattering, 0.05),
  },
  skyFade: {
    control: ERenderSettingControl.SLIDER,
    format: formatFogSkyFade,
    isInert: isEngineFog,
    label: "Sky fade from",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.skyFade, 0.05),
  },
  sunColor: {
    control: ERenderSettingControl.SLIDER,
    format: formatFogShare,
    isInert: isEngineFog,
    label: "Sun colour",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.sunColor, 0.05),
  },
});
