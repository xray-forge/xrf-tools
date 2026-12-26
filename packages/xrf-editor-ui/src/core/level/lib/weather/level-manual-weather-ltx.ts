import { EXrayEngine, XrayEngine } from "@xrf/ipc/types/xrf-engine-target";
import { WEATHER_EXTENDED_WIND_SPEED } from "@xrf/ipc/types/xrf-environment";

import { ILevelManualWeather } from "@/core/level/lib/weather/level-manual-weather";
import { LEVEL_MANUAL_WEATHER_KEYS } from "@/core/level/lib/weather/level-manual-weather-keys";
import { formatLevelWeatherTime } from "@/core/level/lib/weather/level-weather-time";

/**
 * Number of decimals written, as in the game's own weathers.
 */
const DIGITS: number = 6;

/**
 * Input for writing the manual keyframe as LTX.
 */
export interface ILevelManualWeatherLtxInput {
  manual: ILevelManualWeather;
  /** Time of day in seconds since midnight, which names the section. */
  time: number;
  /**
   * Engine whose keys are written.
   *
   * The extended engine places its sun by the sun table and reads a single tree key.
   */
  engine: XrayEngine;
}

/**
 * Formats the manual keyframe as an `[HH:MM:SS]` section of a weather config, with the keys the engine reads.
 *
 * The `ambient` key is left out, since the target file defines its own.
 *
 * @param input - Keyframe, time and engine.
 * @returns The section text.
 */
export function toLevelManualWeatherLtx(input: ILevelManualWeatherLtxInput): string {
  const { manual, time, engine } = input;
  const isVanilla: boolean = engine === EXrayEngine.VANILLA;
  const [cloudsRed, cloudsGreen, cloudsBlue, cover] = manual.cloudsColor;
  const keys: Array<[string, string]> = [
    [LEVEL_MANUAL_WEATHER_KEYS.skyTexture, manual.skyTexture],
    [LEVEL_MANUAL_WEATHER_KEYS.skyColor, toList(manual.skyColor)],
    [LEVEL_MANUAL_WEATHER_KEYS.skyRotation, toNumber(manual.skyRotation)],
    [LEVEL_MANUAL_WEATHER_KEYS.cloudsTexture, manual.cloudsTexture],
    // The engine scales the colour by half of the fifth component, so 2 keeps it unchanged.
    [LEVEL_MANUAL_WEATHER_KEYS.cloudsColor, toList([cloudsRed, cloudsGreen, cloudsBlue, cover, 2])],
    ...(isVanilla
      ? [[LEVEL_MANUAL_WEATHER_KEYS.cloudsRotation, toNumber(manual.cloudsRotation)] as [string, string]]
      : []),
    [LEVEL_MANUAL_WEATHER_KEYS.farPlane, toNumber(manual.farPlane)],
    [LEVEL_MANUAL_WEATHER_KEYS.fogColor, toList(manual.fogColor)],
    [LEVEL_MANUAL_WEATHER_KEYS.fogDistance, toNumber(manual.fogDistance)],
    [LEVEL_MANUAL_WEATHER_KEYS.fogDensity, toNumber(manual.fogDensity)],
    [LEVEL_MANUAL_WEATHER_KEYS.rainDensity, toNumber(manual.rainDensity)],
    [LEVEL_MANUAL_WEATHER_KEYS.rainColor, toList(manual.rainColor)],
    [
      LEVEL_MANUAL_WEATHER_KEYS.windSpeed,
      toNumber(isVanilla ? manual.windSpeed : manual.windSpeed / WEATHER_EXTENDED_WIND_SPEED),
    ],
    [LEVEL_MANUAL_WEATHER_KEYS.windDirection, toNumber(manual.windDirection)],
    [LEVEL_MANUAL_WEATHER_KEYS.hemisphereColor, toList(manual.hemisphereColor)],
    [LEVEL_MANUAL_WEATHER_KEYS.sunColor, toList(manual.sunColor)],
    [LEVEL_MANUAL_WEATHER_KEYS.sun, manual.sun],
    [LEVEL_MANUAL_WEATHER_KEYS.sunShaftsIntensity, toNumber(manual.sunShaftsIntensity)],
    [LEVEL_MANUAL_WEATHER_KEYS.ambientColor, toList(manual.ambientColor)],
    [LEVEL_MANUAL_WEATHER_KEYS.waterIntensity, toNumber(manual.waterIntensity)],
    [LEVEL_MANUAL_WEATHER_KEYS.thunderboltCollection, manual.thunderboltCollection],
    [LEVEL_MANUAL_WEATHER_KEYS.thunderboltDuration, toNumber(manual.thunderboltDuration)],
    [LEVEL_MANUAL_WEATHER_KEYS.thunderboltPeriod, toNumber(manual.thunderboltPeriod)],
    ...(isVanilla
      ? ([
          [LEVEL_MANUAL_WEATHER_KEYS.sunAltitude, toNumber(manual.sunAltitude)],
          [LEVEL_MANUAL_WEATHER_KEYS.sunLongitude, toNumber(manual.sunLongitude)],
          [LEVEL_MANUAL_WEATHER_KEYS.treesAmplitude, toNumber(manual.treesAmplitude)],
          [LEVEL_MANUAL_WEATHER_KEYS.treesSpeed, toNumber(manual.treesSpeed)],
          [LEVEL_MANUAL_WEATHER_KEYS.treesRotation, toNumber(manual.treesRotation)],
          [LEVEL_MANUAL_WEATHER_KEYS.treesWave, toList(manual.treesWave)],
        ] as Array<[string, string]>)
      : ([["tree_amplitude_intensity", toNumber(manual.treesAmplitude)]] as Array<[string, string]>)),
  ];

  return [
    `[${formatLevelWeatherTime(time, true)}]`,
    // Matches the LTX formatter: one space around the separator, and none after it for an empty value.
    ...keys.map(([key, value]) => (value === "" ? `${key} =` : `${key} = ${value}`)),
    "",
  ].join("\n");
}

function toNumber(value: number): string {
  return String(Number(value.toFixed(DIGITS)));
}

function toList(values: ReadonlyArray<number>): string {
  return values.map(toNumber).join(", ");
}
