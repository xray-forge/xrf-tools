import { useInjection } from "@wirestate/react";
import { Optional } from "@xrf/types";
import { useCallback } from "react";

import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import { LevelWeatherService } from "@/core/level/services/level-weather";

/**
 * Label of a reset to the weather the keys were seeded from.
 */
export const LEVEL_WEATHER_RESET_LABEL: string = "Reset to the weather";

/**
 * Returns the reset of a popover section that edits the manual keyframe.
 *
 * @param keys - Keyframe keys of the section; pass a constant of `level-manual-weather-groups`, so the reference is
 *   stable between renders.
 * @returns The reset, or `undefined` while the weather lights the level or no key differs from its seed.
 */
export function useLevelWeatherReset(keys: ReadonlyArray<keyof ILevelManualWeather>): Optional<() => void> {
  const weatherService: LevelWeatherService = useInjection(LevelWeatherService);

  const reset = useCallback(() => weatherService.resetManual(keys), [weatherService, keys]);

  return weatherService.isManualResettable(keys) ? reset : undefined;
}
