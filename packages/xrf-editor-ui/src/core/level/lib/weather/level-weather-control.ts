import { clamp } from "@xrf/math";

/**
 * Noon, in seconds since midnight.
 */
export const LEVEL_WEATHER_NOON: number = 12 * 60 * 60;

/**
 * Limits of the engine's time factor.
 */
export const LEVEL_WEATHER_FACTOR_LIMITS = { max: 1000, min: 1 } as const;

/**
 * Clock options of a level's weather.
 */
export interface ILevelWeatherControl {
  /** Game seconds per real second, the engine's time factor. */
  factor: number;
  isPaused: boolean;
  /** Whether a vanilla weather places the sun astronomically instead of by its keyframes. */
  isDynamicSun: boolean;
}

/**
 * Default clock options: paused, with the engine's default time factor.
 */
export const DEFAULT_LEVEL_WEATHER_CONTROL: ILevelWeatherControl = {
  factor: 12,
  isDynamicSun: false,
  isPaused: true,
};

/**
 * Rounds a time factor to a whole number within the engine's limits.
 */
export function toLevelWeatherFactor(factor: number): number {
  return clamp(Math.round(factor), LEVEL_WEATHER_FACTOR_LIMITS.min, LEVEL_WEATHER_FACTOR_LIMITS.max);
}
