import { TLevelGrassOptions, withoutLevelFeatureKeys } from "@/core/level/lib/features/level-feature-options";
import { TRenderFoliageSettings } from "@/core/render/lib/settings/choice/render-feature-settings";

/**
 * Foliage settings of the Wind popover: the motion of trees and grass.
 */
export const LEVEL_FOLIAGE_MOTION_KEYS: ReadonlyArray<keyof TRenderFoliageSettings> = [
  "mode",
  "minSpeed",
  "grassSpeed",
  "grassTurbulence",
  "grassPush",
  "grassWave",
  "gusts",
  "gustSpacing",
  "treesSpeed",
  "treesTrunk",
  "treesBend",
];

/**
 * Foliage settings of the Grass popover for sunlight passing through leaves and grass.
 */
export const LEVEL_FOLIAGE_LIGHT_KEYS: ReadonlyArray<keyof TRenderFoliageSettings> = ["sssIntensity", "sssColor"];

/**
 * Foliage settings of the Grass popover for the shadows of leaves.
 */
export const LEVEL_FOLIAGE_SHADOW_KEYS: ReadonlyArray<keyof TRenderFoliageSettings> = ["shadowStrength"];

/**
 * Removes some foliage settings from a view's grass overrides, so they follow the settings again.
 *
 * The other foliage values are kept. The foliage is removed once none is left.
 *
 * @param grass - Grass overrides of the view.
 * @param keys - Foliage settings to reset.
 * @returns The new grass overrides.
 */
export function resetLevelFoliageKeys(
  grass: Partial<TLevelGrassOptions>,
  keys: ReadonlyArray<keyof TRenderFoliageSettings>
): Partial<TLevelGrassOptions> {
  const { foliage, ...rest } = grass;
  const kept: Partial<TRenderFoliageSettings> = withoutLevelFeatureKeys<TRenderFoliageSettings>(foliage ?? {}, keys);

  return Object.keys(kept).length ? { ...rest, foliage: kept } : rest;
}
