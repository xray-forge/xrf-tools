import { WeatherDescriptor } from "@xrf/ipc/types/xrf-environment";
import { ELevelSource, SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { clamp } from "@xrf/math";
import { isRecord, Maybe, Nullable } from "@xrf/types";

import {
  ILevelManualWeather,
  readLevelManualBase,
  readLevelManualWeather,
} from "@/core/level/lib/weather/level-manual-weather";
import { ILevelSunShaftsOptions, toLevelSunShaftsOptions } from "@/core/level/lib/weather/level-sun-shafts-options";
import {
  DEFAULT_LEVEL_WEATHER_CONTROL,
  ILevelWeatherControl,
  toLevelWeatherFactor,
} from "@/core/level/lib/weather/level-weather-control";
import { ILevelWeatherSeed } from "@/core/level/lib/weather/level-weather-seed";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";
import { WEATHER_DAY_LENGTH } from "@/core/level/lib/weather/weather-day";
import { LEVEL_WEATHER_STORAGE_KEY, parseLocalStorageValueSafe, setLocalStorageValueSafe } from "@/core/storage";

/**
 * Largest number of remembered levels; the least recently played are dropped first.
 */
const REMEMBERED_LEVELS: number = 32;

/**
 * Largest stored length in characters; the least recently played levels are dropped first.
 */
const REMEMBERED_LENGTH: number = 64 * 1024;

/**
 * Version of the stored form; entries of any other version are dropped, not migrated.
 */
const LEVEL_PERSISTED_WEATHER_VERSION: number = 4;

/**
 * Stored weather state of a level, restored when it opens.
 */
export interface ILevelPersistedWeather {
  source: ELevelWeatherSource;
  /** Cycle name, or an empty string for none. */
  cycle: string;
  /** Time of day in seconds since midnight. */
  time: number;
  control: ILevelWeatherControl;
  /** Manual keyframe, or null when none was set. */
  manual: Nullable<ILevelManualWeather>;
  /** Descriptor the manual keyframe was seeded from, which supplies the keys it does not set, or null. */
  base: Nullable<WeatherDescriptor>;
  /** Cycle and time the manual keyframe was seeded from, or null. */
  seed: Nullable<ILevelWeatherSeed>;
  /** Steps and minimum density of the sun shafts. */
  sunShafts: ILevelSunShaftsOptions;
}

/**
 * Returns the storage key of a level's weather.
 *
 * The key includes the level's roots, so levels of the same name in two games are remembered separately.
 */
export function toLevelPersistedWeatherKey(level: SelectedLevelDescription): string {
  const source: string = level.source.kind === ELevelSource.ASSET ? level.source.logicalPath : level.source.path;

  return [...level.roots.roots.map((root) => root.path), source].join("|").toLowerCase();
}

/**
 * Reads a level's stored weather, or returns null when it is missing or unreadable.
 */
export function readLevelPersistedWeather(key: string): Nullable<ILevelPersistedWeather> {
  return toLevelPersistedWeather(readMemories()[key]);
}

/**
 * Stores a level's weather as the most recently played.
 *
 * @param key - Key from `toLevelPersistedWeatherKey`.
 * @param memory - Current weather state.
 */
export function writeLevelPersistedWeather(key: string, memory: ILevelPersistedWeather): void {
  const memories: Record<string, unknown> = readMemories();

  delete memories[key];

  // Insertion order is the order of last use, with the newest last.
  const entry: [string, unknown] = [key, { ...memory, version: LEVEL_PERSISTED_WEATHER_VERSION }];
  const kept: Array<[string, unknown]> = [...Object.entries(memories), entry].slice(-REMEMBERED_LEVELS);

  let written: string = JSON.stringify(Object.fromEntries(kept));

  while (written.length > REMEMBERED_LENGTH && kept.length > 1) {
    kept.shift();
    written = JSON.stringify(Object.fromEntries(kept));
  }

  setLocalStorageValueSafe(LEVEL_WEATHER_STORAGE_KEY, written);
}

/**
 * Validates a stored value, or returns null when it is not a weather state of the current version.
 */
export function toLevelPersistedWeather(stored: unknown): Nullable<ILevelPersistedWeather> {
  if (!isRecord(stored) || !isRecord(stored.control) || stored.version !== LEVEL_PERSISTED_WEATHER_VERSION) {
    return null;
  }

  const { source, cycle, time, control } = stored;
  const factor: Maybe<unknown> = control.factor;
  const manual: Nullable<ILevelManualWeather> = stored.manual === null ? null : readLevelManualWeather(stored.manual);
  const base: Nullable<WeatherDescriptor> = stored.base === null ? null : readLevelManualBase(stored.base);
  const seed: Nullable<ILevelWeatherSeed> = toSeed(stored.seed);

  if (
    !Object.values(ELevelWeatherSource).includes(source as ELevelWeatherSource) ||
    typeof cycle !== "string" ||
    typeof time !== "number" ||
    !Number.isFinite(time) ||
    (stored.manual !== null && !manual) ||
    (stored.base !== null && !base)
  ) {
    return null;
  }

  return {
    base,
    control: {
      factor:
        typeof factor === "number" && Number.isFinite(factor)
          ? toLevelWeatherFactor(factor)
          : DEFAULT_LEVEL_WEATHER_CONTROL.factor,
      isDynamicSun: control.isDynamicSun === true,
      isPaused: control.isPaused !== false,
    },
    cycle,
    manual,
    seed,
    source: source as ELevelWeatherSource,
    sunShafts: toLevelSunShaftsOptions(stored.sunShafts),
    time: clamp(time, 0, WEATHER_DAY_LENGTH - 1),
  };
}

function toSeed(stored: unknown): Nullable<ILevelWeatherSeed> {
  return isRecord(stored) && typeof stored.cycle === "string" && typeof stored.time === "number"
    ? { cycle: stored.cycle, time: stored.time, weather: readLevelManualWeather(stored.weather) }
    : null;
}

function readMemories(): Record<string, unknown> {
  const stored: unknown = parseLocalStorageValueSafe(LEVEL_WEATHER_STORAGE_KEY);

  return isRecord(stored) ? { ...stored } : {};
}
