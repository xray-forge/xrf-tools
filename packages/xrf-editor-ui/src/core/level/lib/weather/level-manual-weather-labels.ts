import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import { LEVEL_MANUAL_WEATHER_KEYS } from "@/core/level/lib/weather/level-manual-weather-keys";

/**
 * Label of each field of the manual keyframe; the tooltip shows its config key.
 */
export const LEVEL_MANUAL_WEATHER_LABELS: Readonly<Record<keyof ILevelManualWeather, string>> = {
  ambientColor: "Ambient colour",
  cloudsColor: "Cloud colour",
  cloudsRotation: "Cloud rotation",
  cloudsTexture: "Cloud texture",
  farPlane: "View distance",
  fogColor: "Fog colour",
  fogDensity: "Fog density",
  fogDistance: "Fog distance",
  hemisphereColor: "Hemisphere colour",
  rainColor: "Rain colour",
  rainDensity: "Rain density",
  skyColor: "Sky colour",
  skyRotation: "Sky rotation",
  skyTexture: "Sky texture",
  sun: "Flare set",
  // The engine calls `setHP(sun_altitude, sun_longitude)`, so the first is the bearing and the second the pitch.
  sunAltitude: "Bearing",
  sunColor: "Sun colour",
  sunLongitude: "Elevation",
  sunShaftsIntensity: "Sun shaft intensity",
  thunderboltCollection: "Lightning bolts",
  thunderboltDuration: "Bolt duration",
  thunderboltPeriod: "Time between bolts",
  treesAmplitude: "Tree sway",
  treesRotation: "Tree sway angle",
  treesSpeed: "Tree sway speed",
  treesWave: "Tree wave",
  waterIntensity: "Water intensity",
  windDirection: "Wind direction",
  windSpeed: "Wind speed",
};

/**
 * Fields shown negated: `sun_longitude` grows downwards, so the elevation is its negation.
 */
export const LEVEL_MANUAL_WEATHER_NEGATED: ReadonlySet<keyof ILevelManualWeather> = new Set(["sunLongitude"]);

/**
 * Returns the tooltip of a manual keyframe field, which names its config key.
 */
export function describeLevelManualWeatherKey(field: keyof ILevelManualWeather): string {
  return `Weather key: ${LEVEL_MANUAL_WEATHER_KEYS[field]}`;
}
