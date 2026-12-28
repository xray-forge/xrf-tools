import { formatNumber } from "@xrf/format";
import {
  ERenderLightFalloff,
  ERenderLightShadowFilter,
  ERenderLightShafts,
  RenderLightFalloff,
  RenderLightShadowFilter,
  RenderLightShafts,
} from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { isVolumetricOff } from "@/core/render/lib/features/lighting/render-volumetric-choices";
import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { isAnchoredLight } from "@/core/render/lib/features/tone/render-light-level-choices";
import {
  IRenderFeatureSettings,
  TRenderLightsSettings,
} from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_LIGHT_SHADOW_FILTER_NAMES: Readonly<Record<RenderLightShadowFilter, string>> = {
  [ERenderLightShadowFilter.ENGINE]: "Engine",
  [ERenderLightShadowFilter.SOFT]: "Soft",
};

/**
 * Returns the label of a lamp shadow filter.
 */
export function describeRenderLightShadowFilter(filter: RenderLightShadowFilter): string {
  return RENDER_LIGHT_SHADOW_FILTER_NAMES[filter];
}

/**
 * Returns whether no lamp scatters shafts: the lights have none, or no volume draws them.
 */
function isShaftless(lights: TRenderLightsSettings, features: IRenderFeatureSettings): boolean {
  return !lights.isVolumetric || isVolumetricOff(features.volumetric);
}

/**
 * Formats a shaft strength as a percentage of the game's.
 */
export function formatShaftStrength(strength: number): string {
  return `${formatNumber(strength * 100, 0)}%`;
}

/**
 * Options of the lamp falloff.
 */
export const RENDER_LIGHT_FALLOFF_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderLightFalloff>> = [
  { label: "Engine", value: ERenderLightFalloff.ENGINE },
  { label: "Physical", value: ERenderLightFalloff.PHYSICAL },
];

/**
 * Options of the lights that draw shafts.
 */
export const RENDER_LIGHT_SHAFTS_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderLightShafts>> = [
  { label: "Engine", value: ERenderLightShafts.ENGINE },
  { label: "Every light", value: ERenderLightShafts.SHADOWED },
];

/**
 * Options of the lamp shadow filter.
 */
export const RENDER_LIGHT_SHADOW_FILTER_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderLightShadowFilter>> =
  Object.values(ERenderLightShadowFilter).map((value: RenderLightShadowFilter) => ({
    label: describeRenderLightShadowFilter(value),
    value,
  }));

/**
 * Control declarations of the light settings.
 */
export const RENDER_LIGHTS_SETTINGS: TRenderSettings<TRenderLightsSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.lights,
  {
    falloff: {
      control: ERenderSettingControl.CHOICE,
      isEntryDescribed: true,
      label: "Falloff",
      note: (_: TRenderLightsSettings, features: IRenderFeatureSettings) =>
        isAnchoredLight(features) ? undefined : "The current light level does not use it.",
      options: RENDER_LIGHT_FALLOFF_OPTIONS,
    },
    isEnabled: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Lights",
    },
    isLevelLights: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Level lights",
    },
    isShadowed: {
      control: ERenderSettingControl.CHECKBOX,
      label: "Shadows",
    },
    isVolumetric: {
      control: ERenderSettingControl.CHECKBOX,
      entryLabel: "Shafts",
      isInert: (_: TRenderLightsSettings, features: IRenderFeatureSettings) => isVolumetricOff(features.volumetric),
      label: "Light shafts",
    },
    shadowFilter: {
      control: ERenderSettingControl.CHOICE,
      entryLabel: "Filter",
      isInert: (lights: TRenderLightsSettings) => !lights.isShadowed,
      label: "Shadow filter",
      options: RENDER_LIGHT_SHADOW_FILTER_OPTIONS,
    },
    shafts: {
      control: ERenderSettingControl.CHOICE,
      entryLabel: "From",
      isEntryDescribed: true,
      isInert: isShaftless,
      label: "Shafts from",
      options: RENDER_LIGHT_SHAFTS_OPTIONS,
    },
    shaftStrength: {
      control: ERenderSettingControl.SLIDER,
      entryLabel: "Strength",
      format: formatShaftStrength,
      isInert: isShaftless,
      label: "Shaft strength",
      limits: toRenderLimits(RENDER_FEATURE_SCHEMA.lights.shaftStrength, 0.05),
    },
  }
);
