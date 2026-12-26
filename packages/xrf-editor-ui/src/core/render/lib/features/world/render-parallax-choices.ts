import { formatNumber, formatPercent } from "@xrf/format";
import { ERenderParallaxMode, RenderParallaxMode } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderParallaxSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Slider bounds of the parallax occlusion values, narrower than the renderer's.
 */
const RENDER_PARALLAX_LIMITS = {
  blending: { max: 1, min: 0, step: 0.05 },
  cavity: { max: 2, min: 0, step: 0.05 },
  height: { max: 0.12, min: 0.005, step: 0.005 },
  range: { max: 60, min: 5, step: 1 },
  shadow: { max: 1, min: 0, step: 0.05 },
  steps: { max: 48, min: 4, step: 1 },
  surfaceHeight: { max: 0.06, min: 0.005, step: 0.005 },
  surfaceRange: { max: 100, min: 4, step: 1 },
  surfaceSmoothing: { max: 0.25, min: 0, step: 0.025 },
} as const satisfies Record<string, IRenderLimits>;

const RENDER_PARALLAX_MODE_DESCRIPTIONS: Readonly<Record<RenderParallaxMode, string>> = {
  [ERenderParallaxMode.STEEP]:
    "Draws steep parallax on surfaces whose texture asks for it and none on terrain, as the game does.",
  [ERenderParallaxMode.OCCLUSION]:
    "Marches terrain and bumped surfaces over their heights, shadows them towards the sun, blends terrain by height.",
};

/**
 * Describes a parallax mode.
 */
export function explainRenderParallaxMode(mode: RenderParallaxMode): string {
  return RENDER_PARALLAX_MODE_DESCRIPTIONS[mode];
}

/**
 * Options of the parallax mode.
 */
export const RENDER_PARALLAX_MODE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderParallaxMode>> = [
  { label: "Steep", value: ERenderParallaxMode.STEEP },
  { label: "Parallax occlusion", value: ERenderParallaxMode.OCCLUSION },
];

/**
 * Formats the most steps a march takes.
 */
export function formatParallaxSteps(steps: number): string {
  return formatNumber(steps, 0);
}

/**
 * Formats the distance the relief is marched to, in metres.
 */
export function formatParallaxRange(range: number): string {
  return `${formatNumber(range, 0)} m`;
}

/**
 * Formats the depth of the relief, in texture coordinates.
 */
export function formatParallaxHeight(height: number): string {
  return formatNumber(height, 3);
}

/**
 * Formats how strongly the relief shadows, blends or darkens, as a percentage.
 */
export function formatParallaxStrength(strength: number): string {
  return formatPercent(strength);
}

/**
 * Returns whether the parallax displaces anything: by the occlusion march, or by the engine's steep parallax while it
 * is on.
 */
export function isRenderParallaxDrawn(parallax: TRenderParallaxSettings): boolean {
  return parallax.isSteep || parallax.mode === ERenderParallaxMode.OCCLUSION;
}

/**
 * Returns whether the occlusion march is off, so its values change nothing.
 */
function isEngineParallax(parallax: TRenderParallaxSettings): boolean {
  return parallax.mode === ERenderParallaxMode.STEEP;
}

/**
 * Control declarations of the parallax settings.
 */
export const RENDER_PARALLAX_SETTINGS: TRenderSettings<TRenderParallaxSettings> = {
  blending: {
    control: ERenderSettingControl.SLIDER,
    description: "How far the terrain's layers blend by height, the one standing highest showing through.",
    format: formatParallaxStrength,
    isInert: isEngineParallax,
    label: "Height blending",
    limits: RENDER_PARALLAX_LIMITS.blending,
  },
  cavity: {
    control: ERenderSettingControl.SLIDER,
    description: "How much the low ground and pores of the relief darken.",
    format: formatParallaxStrength,
    isInert: isEngineParallax,
    label: "Cavities",
    limits: RENDER_PARALLAX_LIMITS.cavity,
  },
  height: {
    control: ERenderSettingControl.SLIDER,
    description: "How deep the relief reaches, in the detail's texture coordinates.",
    format: formatParallaxHeight,
    isInert: isEngineParallax,
    label: "Height",
    limits: RENDER_PARALLAX_LIMITS.height,
  },
  isRefined: {
    control: ERenderSettingControl.CHECKBOX,
    description: "Settles each march where it met the ground by halving its last step three times.",
    isInert: isEngineParallax,
    label: "Refined",
  },
  isSteep: {
    control: ERenderSettingControl.CHECKBOX,
    description: "The engine's steep parallax within 12 m on level surfaces whose texture asks for it.",
    label: "Steep parallax",
  },
  mode: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderParallaxMode,
    isEntryDescribed: true,
    label: "Mode",
    options: RENDER_PARALLAX_MODE_OPTIONS,
  },
  range: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres within which the terrain is marched, faded out over the last fifth.",
    format: formatParallaxRange,
    isInert: isEngineParallax,
    label: "Range",
    limits: RENDER_PARALLAX_LIMITS.range,
  },
  shadow: {
    control: ERenderSettingControl.SLIDER,
    description: "How much of the sun the relief keeps from its own hollows.",
    format: formatParallaxStrength,
    isInert: isEngineParallax,
    label: "Self-shadowing",
    limits: RENDER_PARALLAX_LIMITS.shadow,
  },
  steps: {
    control: ERenderSettingControl.SLIDER,
    description: "Steps a terrain march takes at most, looking along the ground; three looking straight down.",
    format: formatParallaxSteps,
    isInert: isEngineParallax,
    label: "Steps",
    limits: RENDER_PARALLAX_LIMITS.steps,
  },
  surfaceHeight: {
    control: ERenderSettingControl.SLIDER,
    description: "How deep the relief reaches on level surfaces whose texture asks for parallax, 20 cm at most.",
    format: formatParallaxHeight,
    isInert: isEngineParallax,
    label: "Surface height",
    limits: RENDER_PARALLAX_LIMITS.surfaceHeight,
  },
  surfaceRange: {
    control: ERenderSettingControl.SLIDER,
    description: "Metres within which those surfaces are marched, faded out over the last fifth.",
    format: formatParallaxRange,
    isInert: isEngineParallax,
    label: "Surface range",
    limits: RENDER_PARALLAX_LIMITS.surfaceRange,
  },
  surfaceSmoothing: {
    control: ERenderSettingControl.SLIDER,
    description: "How far those surfaces' ragged edges are smoothed, a share of their depth; more flattens grooves.",
    format: formatParallaxStrength,
    isInert: isEngineParallax,
    label: "Surface smoothing",
    limits: RENDER_PARALLAX_LIMITS.surfaceSmoothing,
  },
};
