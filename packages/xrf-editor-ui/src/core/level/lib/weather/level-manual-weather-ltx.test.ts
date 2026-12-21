import { describe, expect, it } from "@jest/globals";
import { EXrayEngine } from "@xrf/ipc/types/xrf-engine-target";

import { DEFAULT_LEVEL_MANUAL_WEATHER } from "@/core/level/lib/weather/level-manual-weather";
import { toLevelManualWeatherLtx } from "@/core/level/lib/weather/level-manual-weather-ltx";

describe("toLevelManualWeatherLtx", () => {
  it("writes the keyframe as a section named by its time, with the keys vanilla reads", () => {
    const text: string = toLevelManualWeatherLtx({
      engine: EXrayEngine.VANILLA,
      manual: { ...DEFAULT_LEVEL_MANUAL_WEATHER, cloudsColor: [0.5, 0.5, 0.5, 0.8] },
      time: 45_296,
    });
    const lines: Array<string> = text.split("\n");

    expect(lines[0]).toBe("[12:34:56]");
    // As the LTX formatter writes entries: nothing aligned, and no space after an empty value's separator.
    expect(text).toContain("\nsky_texture = sky\\sky_7_cube\n");
    expect(text).toContain("\nclouds_color = 0.5, 0.5, 0.5, 0.8, 2\n");
    expect(text).toContain("\nsun_altitude = -68.999985\n");
    expect(text).toContain("\nfog_color = 0.304609, 0.328138, 0.367354\n");
    expect(text).toContain("\ntrees_wave = 0.1, 0.01, 0.11\n");
    expect(text).toContain("\nthunderbolt_collection =\n");
    expect(text).toContain("\nthunderbolt_period = 0\n");
    expect(lines.filter((line: string) => /\s{2,}=|=\s{2,}|\s$/.test(line))).toEqual([]);
    expect(text).not.toContain("tree_amplitude_intensity");
  });

  // The vanilla engine's configs write metres a second, the extended engine's a thousand for the strongest wind, twenty
  // of them.
  it("writes the wind in its engine's units", () => {
    const input = { manual: { ...DEFAULT_LEVEL_MANUAL_WEATHER, windSpeed: 10 }, time: 0 };

    expect(toLevelManualWeatherLtx({ ...input, engine: EXrayEngine.VANILLA })).toContain("\nwind_velocity = 10\n");
    expect(toLevelManualWeatherLtx({ ...input, engine: EXrayEngine.EXTENDED })).toContain("\nwind_velocity = 500\n");
  });

  // The extended engine stands its sun by the sun table and reads Call of Chernobyl's one tree key.
  it("leaves out what an extended engine does not read", () => {
    const text: string = toLevelManualWeatherLtx({
      engine: EXrayEngine.EXTENDED,
      manual: DEFAULT_LEVEL_MANUAL_WEATHER,
      time: 0,
    });

    expect(text.startsWith("[00:00:00]\n")).toBe(true);
    expect(text).toMatch(/tree_amplitude_intensity = 0\.005\n/);
    expect(text).not.toMatch(/sun_altitude|sun_longitude|trees_|clouds_rotation/);
  });
});
