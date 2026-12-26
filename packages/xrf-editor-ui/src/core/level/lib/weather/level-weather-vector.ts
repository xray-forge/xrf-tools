import { DEFAULT_LEVEL_MANUAL_WEATHER, ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import { TLevelManualWeatherVectorKey } from "@/core/level/lib/weather/level-manual-weather-vector-key";

/**
 * Creates a manual keyframe change from the values of a vector field.
 *
 * @param key - Edited key.
 * @param values - New values.
 * @returns The change, with as many components as the key holds and zero for missing ones.
 */
export function toLevelManualWeatherVectorPatch(
  key: TLevelManualWeatherVectorKey,
  values: ReadonlyArray<number>
): Partial<ILevelManualWeather> {
  const held: ReadonlyArray<number> = DEFAULT_LEVEL_MANUAL_WEATHER[key];

  return { [key]: held.map((_: number, index: number) => values[index] ?? 0) };
}
