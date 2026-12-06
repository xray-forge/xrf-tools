import { afterEach, describe, expect, it } from "@jest/globals";

import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { DEFAULT_LEVEL_MANUAL_WEATHER, toLevelManualDescriptor } from "@/core/level/lib/weather/level-manual-weather";
import {
  ILevelPersistedWeather,
  readLevelPersistedWeather,
  toLevelPersistedWeather,
  toLevelPersistedWeatherKey,
  writeLevelPersistedWeather,
} from "@/core/level/lib/weather/level-persisted-weather";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";
import {
  clearLocalStorage,
  getLocalStorageValue,
  LEVEL_WEATHER_STORAGE_KEY,
  setLocalStorageValue,
} from "@/core/storage";

const MEMORY: ILevelPersistedWeather = {
  base: null,
  control: { factor: 60, isDynamicSun: true, isPaused: false },
  cycle: "default_rain",
  manual: null,
  seed: null,
  source: ELevelWeatherSource.WEATHER,
  sunShafts: { minimum: 0.2, steps: 25 },
  time: 3_600,
};

afterEach(() => {
  clearLocalStorage();
});

describe("level persisted weather", () => {
  it("reads back what was written, per level", () => {
    writeLevelPersistedWeather("zaton", MEMORY);
    writeLevelPersistedWeather("jupiter", { ...MEMORY, cycle: "default_clear" });

    expect(readLevelPersistedWeather("zaton")).toEqual(MEMORY);
    expect(readLevelPersistedWeather("jupiter")?.cycle).toBe("default_clear");
    expect(readLevelPersistedWeather("pripyat")).toBeNull();
  });

  it("forgets the least recently played level past thirty-two", () => {
    for (let index: number = 0; index < 33; index += 1) {
      writeLevelPersistedWeather(`level-${index}`, MEMORY);
    }

    expect(readLevelPersistedWeather("level-0")).toBeNull();
    expect(readLevelPersistedWeather("level-32")).toEqual(MEMORY);

    // Played again, the oldest becomes the newest.
    writeLevelPersistedWeather("level-1", MEMORY);
    writeLevelPersistedWeather("level-33", MEMORY);

    expect(readLevelPersistedWeather("level-1")).toEqual(MEMORY);
    expect(readLevelPersistedWeather("level-2")).toBeNull();
  });

  it("reads back the keyframe set by hand and what it was seeded from", () => {
    const memory: ILevelPersistedWeather = {
      ...MEMORY,
      manual: { ...DEFAULT_LEVEL_MANUAL_WEATHER, rainDensity: 0.4 },
      seed: { cycle: "default_rain", time: 3_600, weather: { ...DEFAULT_LEVEL_MANUAL_WEATHER, rainDensity: 0.8 } },
      source: ELevelWeatherSource.MANUAL,
    };

    writeLevelPersistedWeather("zaton", memory);

    expect(readLevelPersistedWeather("zaton")).toEqual(memory);
  });

  // A seed kept before it held its keyframe still says where it came from; a reset falls back to the default then.
  it("reads a seed kept without its keyframe as one holding none", () => {
    writeLevelPersistedWeather("zaton", {
      ...MEMORY,
      seed: { cycle: "default_rain", time: 3_600 } as unknown as ILevelPersistedWeather["seed"],
    });

    expect(readLevelPersistedWeather("zaton")?.seed).toEqual({ cycle: "default_rain", time: 3_600, weather: null });
  });

  it("forgets the least recently played levels past what storage is kept under", () => {
    const manual = { ...DEFAULT_LEVEL_MANUAL_WEATHER, skyTexture: "x".repeat(8_000) };

    for (let index: number = 0; index < 12; index += 1) {
      writeLevelPersistedWeather(`level-${index}`, { ...MEMORY, manual });
    }

    expect((getLocalStorageValue(LEVEL_WEATHER_STORAGE_KEY) ?? "").length).toBeLessThanOrEqual(64 * 1024);
    expect(readLevelPersistedWeather("level-0")).toBeNull();
    expect(readLevelPersistedWeather("level-11")?.manual).toEqual(manual);
  });

  it("drops a memory of another version or with a keyframe that does not read, rather than migrating it", () => {
    const stored = { ...MEMORY, version: 4 };

    expect(toLevelPersistedWeather(stored)).toEqual(MEMORY);
    expect(toLevelPersistedWeather({ ...stored, version: 3 })).toBeNull();
    expect(toLevelPersistedWeather({ ...MEMORY })).toBeNull();
    expect(
      toLevelPersistedWeather({ ...stored, manual: { ...DEFAULT_LEVEL_MANUAL_WEATHER, sunColor: [1, 1] } })
    ).toBeNull();
    expect(toLevelPersistedWeather({ ...stored, manual: { skyTexture: "sky_7_cube" } })).toBeNull();
    expect(toLevelPersistedWeather({ ...stored, base: { skyTexture: "sky_7_cube" } })).toBeNull();
  });

  it("reads back the descriptor a keyframe set by hand was seeded from", () => {
    const base = toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 0, null);

    writeLevelPersistedWeather("zaton", { ...MEMORY, base, manual: DEFAULT_LEVEL_MANUAL_WEATHER });

    expect(readLevelPersistedWeather("zaton")?.base).toEqual(base);
  });

  it("reads nothing out of what does not read as a memory, and keeps what it reads within bounds", () => {
    setLocalStorageValue(LEVEL_WEATHER_STORAGE_KEY, "not json");

    expect(readLevelPersistedWeather("zaton")).toBeNull();
    expect(toLevelPersistedWeather({ ...MEMORY, source: "sky", version: 4 })).toBeNull();
    expect(toLevelPersistedWeather({ ...MEMORY, time: "noon", version: 4 })).toBeNull();
    expect(toLevelPersistedWeather({ ...MEMORY, control: { factor: 5_000 }, time: 100_000, version: 4 })).toEqual({
      ...MEMORY,
      control: { factor: 1000, isDynamicSun: false, isPaused: true },
      time: 86_399,
    });
    expect(toLevelPersistedWeather({ ...MEMORY, sunShafts: { minimum: 2, quality: "ultra" }, version: 4 })).toEqual({
      ...MEMORY,
      sunShafts: { minimum: 0.5, steps: 30 },
    });
  });

  it("keys a level by the roots it opened in, so two games' levels of one name are apart", () => {
    const level = mockSelectedLevelDescription();

    expect(toLevelPersistedWeatherKey(level)).not.toBe(
      toLevelPersistedWeatherKey({
        ...level,
        roots: { ...level.roots, roots: [{ mode: "auto", path: "D:\\anomaly" }] },
      })
    );
  });
});
