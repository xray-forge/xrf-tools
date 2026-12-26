import { wrap } from "@xrf/math";

/**
 * Length of a day in seconds, the engine's `DAY_LENGTH`.
 */
export const WEATHER_DAY_LENGTH: number = 86_400;

/**
 * Wraps a time in seconds to a time of day, in seconds since midnight.
 */
export function toWeatherTimeOfDay(time: number): number {
  return wrap(time, WEATHER_DAY_LENGTH);
}
