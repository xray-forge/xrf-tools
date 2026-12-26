import { WeatherDescriptor } from "@xrf/ipc/types/xrf-environment";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EWorldWeatherPlay, WorldWeatherPlay } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { mockSelectedLevelDescription } from "@/core/level/fixtures/level.mocks";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { mockHeldSessionRoot, mockLetGoSessionRoot } from "@/core/session/fixtures/session-root.mocks";
import { mockContainer } from "@/fixtures/utils/container";

/**
 * Level the weather tests open.
 */
export const LEVEL_WEATHER_SELECTED: SessionSnapshot<SelectedLevelDescription> = {
  sessionId: "level",
  revision: 0,
  value: mockSelectedLevelDescription(),
};

/**
 * Creates a weather service with its own level load service.
 */
export function createLevelWeatherService(): LevelWeatherService {
  return mockContainer([LevelLoadService, LevelWeatherService]).get(LevelWeatherService);
}

/**
 * Opens a level's weather: sets the level held by the load service, then notifies the weather service.
 *
 * @param service - Weather service to open.
 * @param selected - Open level, or null for none.
 * @returns Resolves once the weather settles.
 */
export async function mockOpenLevelWeather(
  service: LevelWeatherService,
  selected: Nullable<SessionSnapshot<SelectedLevelDescription>>
): Promise<void> {
  const loader: LevelLoadService = service["loadService"];

  if (selected) {
    mockHeldSessionRoot(loader.selection, selected);
  } else {
    mockLetGoSessionRoot(loader.selection);
  }

  // These tests do not provision the service, so its subscription to the loader is called directly.
  await service["open"](selected);
}

/**
 * Returns the manual keyframe of a play command, or null for any other play.
 */
export function toWeatherKeyframe(play: Nullable<WorldWeatherPlay>): Nullable<WeatherDescriptor> {
  return play?.kind === EWorldWeatherPlay.KEYFRAME ? play.keyframe : null;
}
