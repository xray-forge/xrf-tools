import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";

/**
 * Sun and light keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_SUN_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "sunColor",
  "sunAltitude",
  "sunLongitude",
  "ambientColor",
  "hemisphereColor",
  "sun",
  "sunShaftsIntensity",
];

/**
 * Sky keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_SKY_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "skyTexture",
  "skyColor",
  "skyRotation",
];

/**
 * Cloud keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_CLOUDS_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "cloudsTexture",
  "cloudsColor",
  "cloudsRotation",
];

/**
 * Fog and view distance keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_FOG_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "fogColor",
  "fogDistance",
  "fogDensity",
  "farPlane",
];

/**
 * Rain keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_RAIN_KEYS: ReadonlyArray<keyof ILevelManualWeather> = ["rainDensity", "rainColor"];

/**
 * Thunder keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_THUNDER_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "thunderboltCollection",
  "thunderboltPeriod",
  "thunderboltDuration",
];

/**
 * Water keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_WATER_KEYS: ReadonlyArray<keyof ILevelManualWeather> = ["waterIntensity"];

/**
 * Wind and tree keys of the manual keyframe that reset together.
 */
export const LEVEL_MANUAL_WEATHER_WIND_KEYS: ReadonlyArray<keyof ILevelManualWeather> = [
  "windSpeed",
  "windDirection",
  "treesAmplitude",
  "treesSpeed",
  "treesRotation",
  "treesWave",
];
