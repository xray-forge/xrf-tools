import { ILevelPersistedWeather } from "@/core/level/lib/weather/level-persisted-weather";

/**
 * Weather state saved while a level map capture borrows the weather, restored by `LevelWeatherService.release`.
 */
export type ILevelSavedWeather = Pick<ILevelPersistedWeather, "cycle" | "source" | "control" | "time">;
