import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";

/**
 * Key of a manual keyframe vector: a colour, or the trees' wave.
 */
export type TLevelManualWeatherVectorKey = {
  [K in keyof ILevelManualWeather]: ILevelManualWeather[K] extends ReadonlyArray<number> ? K : never;
}[keyof ILevelManualWeather];
