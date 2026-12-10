import { formatNumber, formatPercent } from "@xrf/format";
import { ERenderFogColour, ERenderFogMode, RenderFogColour, RenderFogMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { toRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderFogSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

const RENDER_FOG_MODE_DESCRIPTIONS: Readonly<Record<RenderFogMode, string>> = {
  [ERenderFogMode.DISTANCE]: "Draws the weather's distance fog, as the game does.",
  [ERenderFogMode.HEIGHT]:
    "Thickens the distance fog low down, tints it towards the sun and scatters the frame's bright parts into it.",
};

/**
 * @param mode - A fog mode.
 * @returns What it does, in a sentence.
 */
export function explainRenderFogMode(mode: RenderFogMode): string {
  return RENDER_FOG_MODE_DESCRIPTIONS[mode];
}

/** The fog modes, in the order they are offered. */
export const RENDER_FOG_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderFogMode>> = [
  { label: "Distance", value: ERenderFogMode.DISTANCE },
  { label: "Height fog", value: ERenderFogMode.HEIGHT },
];

const RENDER_FOG_COLOUR_DESCRIPTIONS: Readonly<Record<RenderFogColour, string>> = {
  [ERenderFogColour.WEATHER]: "At the anchored light level the fog takes the weather's colour, as the game draws it.",
  [ERenderFogColour.BLEND]:
    "At the anchored light level the fog takes half the weather's colour and half the sky's along each view.",
  [ERenderFogColour.SKY]:
    "At the anchored light level the fog takes the sky's colour along each view, so the land fades into the sky.",
};

/**
 * @param colour - A fog colour.
 * @returns What it does, in a sentence.
 */
export function explainRenderFogColour(colour: RenderFogColour): string {
  return RENDER_FOG_COLOUR_DESCRIPTIONS[colour];
}

/** The fog colours, in the order they are offered. */
export const RENDER_FOG_COLOUR_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderFogColour>> = [
  { label: "Weather", value: ERenderFogColour.WEATHER },
  { label: "Blend", value: ERenderFogColour.BLEND },
  { label: "Sky", value: ERenderFogColour.SKY },
];

/** @returns How far either side of the world's zero the height fog rises over. */
export function formatFogHeight(height: number): string {
  return `${formatNumber(height, 1)} m`;
}

/** @returns How much thicker the height fog makes the distance fog, as a share of it. */
export function formatFogDensity(density: number): string {
  return `+${formatPercent(density)}`;
}

/** @returns The fog's share past which fogged surfaces fade into the sky, or the engine's fade from the first. */
export function formatFogSkyFade(share: number): string {
  return share > 0 ? `${Math.round(share * 100)}% fog` : "Engine";
}

/** @returns A share of the height fog's: its sun colour or its scattering. */
export function formatFogShare(share: number): string {
  return formatPercent(share);
}

/** Whether the fog is the weather's distance fog alone, which none of the height fog's values tune. */
function isEngineFog(fog: TRenderFogSettings): boolean {
  return fog.mode === ERenderFogMode.DISTANCE;
}

/** How each fog setting is set, in the settings and the Fog popover alike. */
export const RENDER_FOG_SETTINGS: TRenderSettings<TRenderFogSettings> = {
  colour: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderFogColour,
    isEntryDescribed: true,
    label: "Colour",
    options: RENDER_FOG_COLOUR_OPTIONS,
  },
  density: {
    control: ERenderSettingControl.SLIDER,
    description: "How much thicker the distance fog grows where the height fog is whole.",
    format: formatFogDensity,
    isInert: isEngineFog,
    label: "Density",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.density, 0.1),
  },
  height: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres either side of the world's zero height over which the height fog rises.",
    format: formatFogHeight,
    isInert: isEngineFog,
    label: "Height",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.height, 0.5),
  },
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderFogMode,
    isEntryDescribed: true,
    label: "Mode",
    options: RENDER_FOG_MODE_OPTIONS,
  },
  scattering: {
    control: ERenderSettingControl.SLIDER,
    description: "How readily the frame's bright parts blur into the fog.",
    format: formatFogShare,
    isInert: isEngineFog,
    label: "Scattering",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.scattering, 0.05),
  },
  skyFade: {
    control: ERenderSettingControl.SLIDER,
    description: "The fog's share past which fogged surfaces fade into the sky; Engine fades them from the first.",
    format: formatFogSkyFade,
    isInert: isEngineFog,
    label: "Sky fade from",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.skyFade, 0.05),
  },
  sunColor: {
    control: ERenderSettingControl.SLIDER,
    description: "How far the height fog takes the sun's colour, looking towards the sun.",
    format: formatFogShare,
    isInert: isEngineFog,
    label: "Sun colour",
    limits: toRenderLimits(RENDER_FEATURE_SCHEMA.fog.sunColor, 0.05),
  },
};
