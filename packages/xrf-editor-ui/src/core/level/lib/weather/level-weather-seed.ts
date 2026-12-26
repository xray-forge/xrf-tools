import { Nullable } from "@xrf/types";

import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";

/**
 * Weather that a manual keyframe was seeded from.
 */
export interface ILevelWeatherSeed {
  cycle: string;
  /** Time of day in seconds since midnight. */
  time: number;
  /** Keyframe shown at that time, which a reset restores, or null when the stored seed has none. */
  weather: Nullable<ILevelManualWeather>;
}
