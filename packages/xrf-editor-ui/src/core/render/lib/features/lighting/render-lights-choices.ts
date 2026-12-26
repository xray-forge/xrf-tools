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

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderLightsSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_LIGHT_FALLOFF_DESCRIPTIONS: Readonly<Record<RenderLightFalloff, string>> = {
  [ERenderLightFalloff.PHYSICAL]:
    "At the anchored light level lights fall off as light does in the world: a pool about the bulb, dimmer towards " +
    "their reach, as much light within it as the game's.",
  [ERenderLightFalloff.ENGINE]:
    "At the anchored light level lights fall off by the game's own curve: flat lamp-lit rooms.",
};

const RENDER_LIGHT_SHAFTS_DESCRIPTIONS: Readonly<Record<RenderLightShafts, string>> = {
  [ERenderLightShafts.ENGINE]:
    "The lights the game gives shafts: those the level asks for, or every light under the extended engine.",
  [ERenderLightShafts.SHADOWED]:
    "Every shadowed light, as the extended engine forces them on: shafts on a level whose lights ask for none.",
};

const RENDER_LIGHT_SHADOW_FILTER_NAMES: Readonly<Record<RenderLightShadowFilter, string>> = {
  [ERenderLightShadowFilter.ENGINE]: "Engine",
  [ERenderLightShadowFilter.SOFT]: "Soft",
};

/**
 * Describes a lamp falloff.
 */
export function explainRenderLightFalloff(falloff: RenderLightFalloff): string {
  return RENDER_LIGHT_FALLOFF_DESCRIPTIONS[falloff];
}

/**
 * Describes a choice of the lights that draw shafts.
 */
export function explainRenderLightShafts(shafts: RenderLightShafts): string {
  return RENDER_LIGHT_SHAFTS_DESCRIPTIONS[shafts];
}

/**
 * Returns the label of a lamp shadow filter.
 */
export function describeRenderLightShadowFilter(filter: RenderLightShadowFilter): string {
  return RENDER_LIGHT_SHADOW_FILTER_NAMES[filter];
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
export const RENDER_LIGHTS_SETTINGS: TRenderSettings<TRenderLightsSettings> = {
  falloff: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderLightFalloff,
    isEntryDescribed: true,
    label: "Falloff",
    options: RENDER_LIGHT_FALLOFF_OPTIONS,
  },
  isEnabled: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Off, only the sun and baked lighting remain.",
    label: "Lights",
  },
  isLevelLights: {
    control: ERenderSettingControl.CHECKBOX,
    description:
      "The level file's static lights, already in its lightmaps, so they add on top. Game setting: r2_allow_r1_lights.",
    label: "Level lights",
  },
  isShadowed: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Shadows from lights the game marks as casting. Cached in an atlas and redrawn only on change.",
    label: "Shadows",
  },
  isVolumetric: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Shafts of light from the shadowed lights. Game setting: r2_volumetric_lights.",
    entryLabel: "Shafts",
    label: "Light shafts",
  },
  shadowFilter: {
    control: ERenderSettingControl.CHOICE,
    description:
      "Engine: the game's fixed four-tap filter. Soft: the extended engine's PCSS, wider with distance from the " +
      "caster.",
    entryLabel: "Filter",
    isInert: (lights: TRenderLightsSettings) => !lights.isShadowed,
    label: "Shadow filter",
    options: RENDER_LIGHT_SHADOW_FILTER_OPTIONS,
  },
  shafts: {
    control: ERenderSettingControl.CHOICE,
    entryLabel: "From",
    explain: explainRenderLightShafts,
    isEntryDescribed: true,
    isInert: (lights: TRenderLightsSettings) => !lights.isVolumetric,
    label: "Shafts from",
    options: RENDER_LIGHT_SHAFTS_OPTIONS,
  },
  shaftStrength: {
    control: ERenderSettingControl.SLIDER,
    description: "How strong every light's shafts are against the game's, in either volumetric light.",
    entryLabel: "Strength",
    format: formatShaftStrength,
    isInert: (lights: TRenderLightsSettings) => !lights.isVolumetric,
    label: "Shaft strength",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.lights.shaftStrength, 0.05),
  },
};
