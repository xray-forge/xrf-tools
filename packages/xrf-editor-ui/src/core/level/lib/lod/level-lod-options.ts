import { formatNumber } from "@xrf/format";

import { TRenderLodSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Level of detail options of a level view.
 */
export interface ILevelLodOptions {
  /** Distance where a clump of trees switches to its impostor, relative to the engine's at `r__geometry_lod` 0.75. */
  distance: number;
}

export const DEFAULT_LEVEL_LOD_OPTIONS: ILevelLodOptions = {
  distance: 1,
};

/**
 * Range and step of each option.
 */
export const LEVEL_LOD_LIMITS = {
  /** From a twentieth of the engine's distance, about arm's length, to three times it, beyond any fog. */
  distance: { max: 3, min: 0.05, step: 0.05 },
} as const;

/**
 * Formats a switch distance as a multiple of the game's.
 */
export function formatLevelLodDistance(distance: number): string {
  return `${formatNumber(distance, 2)}×`;
}

/**
 * Resolves the renderer's level of detail settings for a view.
 *
 * @param features - Level of detail of the settings.
 * @param lod - Switch distance of the view, relative to the settings'.
 * @param isImpostors - State of the toolbar toggle, which cannot enable impostors the settings disable.
 * @returns The settings with the scaled detail.
 */
export function toLevelRendererLod(
  features: TRenderLodSettings,
  lod: ILevelLodOptions,
  isImpostors: boolean
): TRenderLodSettings {
  return {
    ...features,
    // Screen area falls with the square of the distance, and every threshold scales with `geometryLod`.
    geometryLod: features.geometryLod * lod.distance ** 2,
    isImpostors: features.isImpostors && isImpostors,
  };
}
