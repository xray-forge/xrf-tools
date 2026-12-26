import { RenderSunShafts } from "@xrf/ipc/types/xrf-renderer-contract";
import { clamp } from "@xrf/math";

/**
 * Drawing options of a level's sun shafts.
 */
export interface ILevelSunShaftsOptions extends RenderSunShafts {
  /** Steps along a ray, within `RenderSunShafts::STEPS_RANGE`. */
  steps: number;
  /** Minimum density, `r2_sunshafts_min`, from 0 to 0.5; zero keeps the density of the keyframes. */
  minimum: number;
}

/**
 * Default options: 30 steps, the extended engine's high quality, and no minimum density.
 */
export const DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS: ILevelSunShaftsOptions = {
  minimum: 0,
  steps: 30,
};

/**
 * Range and step of `r2_sunshafts_min`, as in the extended engine's console.
 */
export const LEVEL_SUN_SHAFTS_MINIMUM_LIMITS = { max: 0.5, min: 0, step: 0.01 } as const;

/**
 * Range and step of the step count, from the renderer's `RenderSunShafts::STEPS_RANGE`.
 *
 * The recommended range covers the engines' own presets. Above `wastedAbove`, more steps were measured to look the
 * same.
 */
export const LEVEL_SUN_SHAFTS_STEPS_LIMITS = {
  max: 64,
  min: 8,
  recommended: [15, 40],
  step: 1,
  wastedAbove: 48,
} as const;

/**
 * Reads stored sun shaft options.
 *
 * @param stored - Parsed stored value.
 * @returns Options within their limits, with defaults for values that are not numbers.
 */
export function toLevelSunShaftsOptions(stored: unknown): ILevelSunShaftsOptions {
  const source: Partial<Record<keyof ILevelSunShaftsOptions, unknown>> =
    typeof stored === "object" && stored !== null ? stored : {};
  const { minimum, steps } = source;
  const { min, max } = LEVEL_SUN_SHAFTS_MINIMUM_LIMITS;

  return {
    minimum:
      typeof minimum === "number" && Number.isFinite(minimum)
        ? clamp(minimum, min, max)
        : DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS.minimum,
    steps:
      typeof steps === "number" && Number.isFinite(steps)
        ? clamp(Math.round(steps), LEVEL_SUN_SHAFTS_STEPS_LIMITS.min, LEVEL_SUN_SHAFTS_STEPS_LIMITS.max)
        : DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS.steps,
  };
}
