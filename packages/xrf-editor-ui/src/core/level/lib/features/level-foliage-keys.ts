import { TLevelGrassOptions } from "@/core/level/lib/features/level-feature-options";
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
 * Resets some foliage settings in a view's grass overrides.
 *
 * The other foliage values are kept. The foliage is removed once every value equals the settings.
 *
 * @param grass - Grass overrides of the view.
 * @param settings - Foliage of the settings.
 * @param keys - Foliage settings to reset.
 * @returns The new grass overrides.
 */
export function resetLevelFoliageKeys(
  grass: Partial<TLevelGrassOptions>,
  settings: TRenderFoliageSettings,
  keys: ReadonlyArray<keyof TRenderFoliageSettings>
): Partial<TLevelGrassOptions> {
  const { foliage, ...rest } = grass;

  if (!foliage) {
    return rest;
  }

  const next: TRenderFoliageSettings = { ...foliage };

  for (const key of keys) {
    Object.assign(next, { [key]: settings[key] });
  }

  const isSettings: boolean = (Object.keys(settings) as Array<keyof TRenderFoliageSettings>).every(
    (key) => next[key] === settings[key]
  );

  return isSettings ? rest : { ...rest, foliage: next };
}
