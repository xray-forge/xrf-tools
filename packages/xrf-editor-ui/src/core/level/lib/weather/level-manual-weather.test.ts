import { describe, expect, it } from "@jest/globals";
import { WeatherDescriptor } from "@xrf/ipc/types/xrf-environment";

import {
  DEFAULT_LEVEL_MANUAL_WEATHER,
  readLevelManualBase,
  readLevelManualWeather,
  toLevelManualDescriptor,
  toLevelManualSun,
  toLevelManualWeather,
} from "@/core/level/lib/weather/level-manual-weather";

describe("level manual weather", () => {
  // Noon of `default_clear`: `setHP(-69, -30)` sends the light down at 30 degrees.
  it("stands the sun as setHP does, and reads the same angles back out of the direction", () => {
    const keyframe: WeatherDescriptor = toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 43_200, null);
    const [x, y, z] = (keyframe.sunDirection ?? [0, 0, 0]).map((it) => it ?? 0);

    expect(y).toBeCloseTo(-0.5, 5);
    expect(Math.hypot(x, y, z)).toBeCloseTo(1, 5);
    expect(keyframe.skyTextureEnv).toBe("sky\\sky_7_cube#small");
    expect(keyframe.skyRotation).toBeCloseTo(0);

    const back = toLevelManualWeather(keyframe);

    expect(back.sunAltitude).toBeCloseTo(DEFAULT_LEVEL_MANUAL_WEATHER.sunAltitude, 4);
    expect(back.sunLongitude).toBeCloseTo(DEFAULT_LEVEL_MANUAL_WEATHER.sunLongitude, 4);
    expect({ ...back, sunAltitude: 0, sunLongitude: 0 }).toEqual({
      ...DEFAULT_LEVEL_MANUAL_WEATHER,
      sunAltitude: 0,
      sunLongitude: 0,
    });
  });

  it("clamps the rain to a unit, as the engine does", () => {
    expect(toLevelManualDescriptor({ ...DEFAULT_LEVEL_MANUAL_WEATHER, rainDensity: 3 }, 0, null).rainDensity).toBe(1);
  });

  it("stands a level's own sun by the angles its direction comes to", () => {
    const direction: WeatherDescriptor["sunDirection"] = toLevelManualDescriptor(
      DEFAULT_LEVEL_MANUAL_WEATHER,
      0,
      null
    ).sunDirection;
    const [x, y, z] = (direction ?? [0, 0, 0]).map((it) => it ?? 0);
    const sun = toLevelManualSun({ x: x * 4, y: y * 4, z: z * 4 });

    expect(sun?.sunAltitude).toBeCloseTo(-69, 4);
    expect(sun?.sunLongitude).toBeCloseTo(-30, 4);
    expect(toLevelManualSun(null)).toBeNull();
    expect(toLevelManualSun({ x: 0, y: 0, z: 0 })).toBeNull();
  });

  // Keys without a manual field, such as the ambient effects, come from the seeded weather.
  it("describes what it was seeded from, keys it does not set included, until a key is set", () => {
    const base: WeatherDescriptor = {
      ...toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 43_200, null),
      ambient: "ambient_rain",
      bloomThreshold: 2,
      hemiVibrance: 0.7,
      skyTextureEnv: "sky\\sky_7_cube_env",
      wetSurfaceFactor: 0.4,
    };

    expect(toLevelManualDescriptor(toLevelManualWeather(base), 43_200, base)).toEqual({
      ...base,
      sunDirection: expect.any(Array),
    });

    const edited: WeatherDescriptor = toLevelManualDescriptor(
      { ...toLevelManualWeather(base), fogDensity: 0.2, skyTexture: "sky\\sky_noon" },
      43_200,
      base
    );

    expect(edited).toMatchObject({ ambient: "ambient_rain", fogDensity: 0.2, skyTextureEnv: "sky\\sky_noon#small" });
    expect(toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 0, null).ambient).toBeNull();
  });

  it("reads back only a descriptor whose every key reads as what a descriptor holds there", () => {
    const base: WeatherDescriptor = { ...toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 0, null), sun: null };

    expect(readLevelManualBase(JSON.parse(JSON.stringify(base)))).toEqual(base);
    expect(readLevelManualBase({ ...base, ambient: "ambient_rain", sunDirection: null })).not.toBeNull();
    expect(readLevelManualBase({ ...base, skyTexture: null })).toBeNull();
    expect(readLevelManualBase({ ...base, fogColor: [1, 1] })).toBeNull();
    expect(readLevelManualBase({ ...base, isSunFixed: "no" })).toBeNull();
    expect(readLevelManualBase({ ...base, farPlane: undefined })).toBeNull();
    expect(readLevelManualBase([base])).toBeNull();
  });

  it("reads back only a keyframe whose every field reads as what it holds there", () => {
    const stored: unknown = JSON.parse(JSON.stringify(DEFAULT_LEVEL_MANUAL_WEATHER));

    expect(readLevelManualWeather(stored)).toEqual(DEFAULT_LEVEL_MANUAL_WEATHER);
    expect(readLevelManualWeather({ ...DEFAULT_LEVEL_MANUAL_WEATHER, farPlane: "far" })).toBeNull();
    expect(readLevelManualWeather({ ...DEFAULT_LEVEL_MANUAL_WEATHER, fogColor: [1, 1, Infinity] })).toBeNull();
    expect(readLevelManualWeather({ ...DEFAULT_LEVEL_MANUAL_WEATHER, windSpeed: undefined })).toBeNull();
    expect(readLevelManualWeather("sky")).toBeNull();
  });
});
