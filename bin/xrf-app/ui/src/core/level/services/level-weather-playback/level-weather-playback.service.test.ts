import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { listMockInvokeCalls, mockInvoke, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { EWorldViewportEvent, EWorldWeatherPlay, EWorldWeatherTransition } from "@xrf/ipc/types/xrf-world";

import { noteLevelApplied } from "@/core/level/fixtures/level-container";
import { emitViewportEvent, LEVEL_VIEWPORT, mockAttachedLevelRender } from "@/core/level/fixtures/level-render";
import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { mockWorldWeatherReport } from "@/core/level/fixtures/weather.mocks";
import {
  toLevelPersistedWeatherKey,
  writeLevelPersistedWeather,
} from "@/core/level/lib/weather/level-persisted-weather";
import { DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS } from "@/core/level/lib/weather/level-sun-shafts-options";
import { DEFAULT_LEVEL_WEATHER_CONTROL } from "@/core/level/lib/weather/level-weather-control";
import { ELevelWeatherSource } from "@/core/level/lib/weather/level-weather-source";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { clearLocalStorage } from "@/core/storage";
describe("LevelWeatherPlaybackService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
    mockInvoke.mockClear();
    clearLocalStorage();
  });

  // The renderer's clock starts at noon, so the time a level was left at reaches it with the level's weather.
  it("plays a level's weather on from the time it was last left at", async () => {
    writeLevelPersistedWeather(toLevelPersistedWeatherKey(mockSelectedLevelDescription()), {
      base: null,
      control: DEFAULT_LEVEL_WEATHER_CONTROL,
      cycle: "",
      manual: null,
      seed: null,
      source: ELevelWeatherSource.WEATHER,
      sunShafts: DEFAULT_LEVEL_SUN_SHAFTS_OPTIONS,
      time: 7_200,
    });

    await mockAttachedLevelRender();

    await waitFor(() =>
      expect(listMockInvokeCalls(ERenderCommand.SEEK_WEATHER)).toEqual([{ time: 7_200, viewport: LEVEL_VIEWPORT }])
    );
    expect(listMockInvokeCalls(ERenderCommand.PLAY_WEATHER).at(-1)?.play).toEqual({
      kind: EWorldWeatherPlay.CYCLE,
      name: "default_clear",
    });
  });

  it("plays the level's weather in its viewport, runs its clock as asked, and hears where it stands", async () => {
    const { container, weatherPlaybackService } = await mockAttachedLevelRender();
    const weather: LevelWeatherService = container.get(LevelWeatherService);

    await waitFor(() =>
      expect(listMockInvokeCalls(ERenderCommand.PLAY_WEATHER).at(-1)).toEqual({
        play: { kind: EWorldWeatherPlay.CYCLE, name: "default_clear" },
        transition: EWorldWeatherTransition.CUT,
        viewport: LEVEL_VIEWPORT,
      })
    );
    expect(listMockInvokeCalls(ERenderCommand.SET_WEATHER_CONTROL).at(-1)).toEqual({
      control: { factor: 12, isDynamicSun: false, isPaused: true },
      viewport: LEVEL_VIEWPORT,
    });

    mockInvoke.mockClear();
    weather.clock.setPlaying(true);
    weatherPlaybackService.seek(3_600);
    // The same time again seeks again: the clock has run on since.
    weatherPlaybackService.seek(3_600);
    weatherPlaybackService.playEffect("fx_storm");
    weatherPlaybackService.playAmbientEffect();
    weatherPlaybackService.playAmbientEffect();

    await waitFor(() => expect(listMockInvokeCalls(ERenderCommand.PLAY_AMBIENT_EFFECT)).toHaveLength(2));
    expect(listMockInvokeCalls(ERenderCommand.SET_WEATHER_CONTROL)).toEqual([
      { control: { factor: 12, isDynamicSun: false, isPaused: false }, viewport: LEVEL_VIEWPORT },
    ]);
    expect(listMockInvokeCalls(ERenderCommand.SEEK_WEATHER)).toEqual([
      { time: 3_600, viewport: LEVEL_VIEWPORT },
      { time: 3_600, viewport: LEVEL_VIEWPORT },
    ]);
    expect(weather.clock.time).toBe(3_600);
    expect(listMockInvokeCalls(ERenderCommand.PLAY_WEATHER_EFFECT)).toEqual([
      { name: "fx_storm", viewport: LEVEL_VIEWPORT },
    ]);
    expect(listMockInvokeCalls(ERenderCommand.PLAY_AMBIENT_EFFECT)).toEqual([
      { viewport: LEVEL_VIEWPORT },
      { viewport: LEVEL_VIEWPORT },
    ]);

    emitViewportEvent({ kind: EWorldViewportEvent.WEATHER, report: mockWorldWeatherReport({ time: 4_000 }) });
    expect(weather.clock.time).toBe(4_000);
    expect(weather.clock.report?.between).toEqual([0, 43_200]);
  });

  // A refused command leaves the last frame on screen, so it is logged; once, since some are sent every frame.
  it("logs a command the viewport refused, once however often it is sent", async () => {
    const { nativeViewportService, weatherPlaybackService } = await mockAttachedLevelRender();
    const warn = jest.spyOn(nativeViewportService.log, "warn").mockImplementation(() => undefined);

    mockIpcCommands({ [ERenderCommand.SEEK_WEATHER]: () => Promise.reject(new Error("invalid time")) });
    weatherPlaybackService.seek(60);
    weatherPlaybackService.seek(120);

    await waitFor(() => expect(warn).toHaveBeenCalled());
    expect(warn).toHaveBeenCalledTimes(1);
    expect(warn).toHaveBeenCalledWith("A native viewport command failed:", "seekWeather", new Error("invalid time"));
  });

  it("names the sun or moon the sky draws, from what the viewport applied", async () => {
    const { nativeViewportService, weatherPlaybackService } = await mockAttachedLevelRender();

    expect(weatherPlaybackService.drawnSun).toBeNull();

    noteLevelApplied(nativeViewportService, { sun: "sun_default" });

    expect(weatherPlaybackService.drawnSun).toBe("sun_default");
  });
});
