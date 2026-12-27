import { formatNumber } from "@xrf/format";
import { ERenderTerrainTiling, RenderTerrainTiling } from "@xrf/ipc/types/xrf-renderer-contract";
import { IChoiceFormRowOption } from "@xrf/ui/form/choice-row";

import { IRenderLimits } from "@/core/render/lib/features/render-limits";
import { ERenderSettingControl, toRenderSettings, TRenderSettings } from "@/core/render/lib/features/render-setting";
import { TRenderTerrainSettings } from "@/core/render/lib/settings/choice/render-feature-settings";
import { RENDER_FEATURE_SCHEMA } from "@/core/render/lib/settings/schema/render-feature-schema";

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
export const RENDER_TERRAIN_SETTINGS: TRenderSettings<TRenderTerrainSettings> = toRenderSettings(
  RENDER_FEATURE_SCHEMA.terrain,
  {
    rotation: {
      control: ERenderSettingControl.SLIDER,
      format: formatTerrainRotation,
      isInert: isEngineTiling,
      label: "Rotation",
      limits: RENDER_TERRAIN_LIMITS.rotation,
    },
    scale: {
      control: ERenderSettingControl.SLIDER,
      format: formatTerrainScale,
      isInert: isEngineTiling,
      label: "Scale",
      limits: RENDER_TERRAIN_LIMITS.scale,
    },
    sharpness: {
      control: ERenderSettingControl.SLIDER,
      format: formatTerrainSharpness,
      isInert: isEngineTiling,
      label: "Blend sharpness",
      limits: RENDER_TERRAIN_LIMITS.sharpness,
    },
    tiling: {
      control: ERenderSettingControl.CHOICE,
      label: "Tiling",
      options: RENDER_TERRAIN_TILING_OPTIONS,
    },
  }
);
