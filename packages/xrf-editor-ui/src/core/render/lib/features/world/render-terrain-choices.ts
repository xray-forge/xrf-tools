import { formatNumber } from "@xrf/format";
import { ERenderTerrainTiling, RenderTerrainTiling } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderTerrainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Slider bounds of the hex tiling values, narrower than the renderer's.
 *
 * Past a scale of 4 the hexagons shrink to a blur of copies. Past a sharpness of 16 their seams show as hard edges.
 */
const RENDER_TERRAIN_LIMITS = {
  rotation: { max: 1, min: 0, step: 0.05 },
  scale: { max: 4, min: 0.5, step: 0.25 },
  sharpness: { max: 16, min: 1, step: 0.5 },
} as const satisfies Record<string, IRenderLimits>;

const RENDER_TERRAIN_TILING_DESCRIPTIONS: Readonly<Record<RenderTerrainTiling, string>> = {
  [ERenderTerrainTiling.ENGINE]:
    "The terrain's details repeat as a grid, every few metres the same, as the game draws them.",
  [ERenderTerrainTiling.HEX_TILING]:
    "The terrain's details are shifted at random over small hexagons and blended at their seams, so no repeat of the " +
    "ground lines up with the next.",
};

/**
 * Describes a terrain tiling.
 */
export function explainRenderTerrainTiling(tiling: RenderTerrainTiling): string {
  return RENDER_TERRAIN_TILING_DESCRIPTIONS[tiling];
}

/**
 * Options of the terrain tiling.
 */
export const RENDER_TERRAIN_TILING_OPTIONS: ReadonlyArray<IChoiceFormRowOption<RenderTerrainTiling>> = [
  { label: "Engine", value: ERenderTerrainTiling.ENGINE },
  { label: "Hex tiling", value: ERenderTerrainTiling.HEX_TILING },
];

/**
 * Formats the density of the hexagons, as a multiple of the hex tiling demo's.
 */
export function formatTerrainScale(scale: number): string {
  return `${formatNumber(scale, 2)}×`;
}

/**
 * Formats the most a copy turns either way, a share of a half turn, in degrees.
 */
export function formatTerrainRotation(rotation: number): string {
  return `±${formatNumber(rotation * 180, 0)}°`;
}

/**
 * Formats the blend exponent, which sets how sharply the copies meet.
 */
export function formatTerrainSharpness(sharpness: number): string {
  return formatNumber(sharpness, 1);
}

/**
 * Returns whether the details repeat in the game's grid, so the hex tiling values change nothing.
 */
function isEngineTiling(terrain: TRenderTerrainSettings): boolean {
  return terrain.tiling === ERenderTerrainTiling.ENGINE;
}

/**
 * Control declarations of the terrain settings.
 */
export const RENDER_TERRAIN_SETTINGS: TRenderSettings<TRenderTerrainSettings> = {
  rotation: {
    control: ERenderSettingControl.SLIDER,
    description:
      "How far each hexagon's copy turns. The details carry painted light and shade, which turns with them and " +
      "mottles the ground, so none by default.",
    format: formatTerrainRotation,
    isInert: isEngineTiling,
    label: "Rotation",
    limits: RENDER_TERRAIN_LIMITS.rotation,
  },
  scale: {
    control: ERenderSettingControl.SLIDER,
    description:
      "How small the hexagons are: larger scatters fine repeated features such as rows of pebbles, smaller " +
      "keeps more of each detail whole.",
    format: formatTerrainScale,
    isInert: isEngineTiling,
    label: "Scale",
    limits: RENDER_TERRAIN_LIMITS.scale,
  },
  sharpness: {
    control: ERenderSettingControl.SLIDER,
    description: "How sharply the copies meet: lower blends wider, softer seams; higher keeps each copy whole.",
    format: formatTerrainSharpness,
    isInert: isEngineTiling,
    label: "Blend sharpness",
    limits: RENDER_TERRAIN_LIMITS.sharpness,
  },
  tiling: {
    control: ERenderSettingControl.CHOICE,
    explain: explainRenderTerrainTiling,
    label: "Tiling",
    options: RENDER_TERRAIN_TILING_OPTIONS,
  },
};
