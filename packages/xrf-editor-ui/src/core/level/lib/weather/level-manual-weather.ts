import { WeatherDescriptor } from "@xrf/ipc/types/xrf-environment";
import { Vector3d } from "@xrf/ipc/types/xrf-math";
import { IPoint3, saturate, toDegrees, toDirection, toHeadingPitch, toPoint3, toRadians, TVector3 } from "@xrf/math";
import { Nullable } from "@xrf/types";

/**
 * Suffix that turns a sky texture reference into its irradiance cube.
 */
const ENVIRONMENT_SUFFIX: string = "#small";

/**
 * Weather keyframe set by hand, with the values a weather config holds.
 *
 * Angles are in degrees, colours as the engine holds them, and wind speed in metres per second for every engine.
 */
export interface ILevelManualWeather {
  skyTexture: string;
  skyColor: TVector3;
  /** Degrees. */
  skyRotation: number;
  /** Texture reference, or an empty string for none. */
  cloudsTexture: string;
  /** Colour already scaled by its multiplier, with the cloud cover in alpha. */
  cloudsColor: readonly [number, number, number, number];
  /** Degrees. */
  cloudsRotation: number;
  farPlane: number;
  fogColor: TVector3;
  fogDistance: number;
  fogDensity: number;
  hemisphereColor: readonly [number, number, number, number];
  sunColor: TVector3;
  /** Sun heading in degrees, the first argument of `setHP`. */
  sunAltitude: number;
  /** Sun pitch in degrees, the second argument of `setHP`. */
  sunLongitude: number;
  /** `suns.ltx` section of the lens flare, which includes the sun's sprite, or an empty string for none. */
  sun: string;
  /** Density of the sun's light shafts. */
  sunShaftsIntensity: number;
  ambientColor: TVector3;
  waterIntensity: number;
  rainDensity: number;
  rainColor: TVector3;
  /** Metres per second. */
  windSpeed: number;
  /** Degrees. */
  windDirection: number;
  treesAmplitude: number;
  treesSpeed: number;
  treesRotation: number;
  treesWave: TVector3;
  /** `thunderbolt_collections.ltx` section of the lightning, or an empty string for none. */
  thunderboltCollection: string;
  /** Seconds between strikes. */
  thunderboltPeriod: number;
  /** Seconds a strike lasts. */
  thunderboltDuration: number;
}

/**
 * Noon of `default_clear` (`configs/environment/weathers/default_clear.ltx`, `[12:00:00]`), with the engine's tree
 * sway.
 */
export const DEFAULT_LEVEL_MANUAL_WEATHER: ILevelManualWeather = {
  ambientColor: [0.02, 0.02, 0.02],
  cloudsColor: [0, 0, 0, 0],
  cloudsRotation: 0,
  cloudsTexture: "sky\\sky_oblaka",
  farPlane: 350,
  fogColor: [0.304609, 0.328138, 0.367354],
  fogDensity: 0.9,
  fogDistance: 350,
  hemisphereColor: [0.470588, 0.368627, 0.329412, 1],
  rainColor: [0.68, 0.64, 0.6],
  rainDensity: 0,
  skyColor: [0.851001, 0.851001, 0.851001],
  skyRotation: 0,
  skyTexture: "sky\\sky_7_cube",
  sunAltitude: -68.999985,
  sunColor: [0.905882, 0.839216, 0.694118],
  sunLongitude: -30,
  sun: "gradient1",
  sunShaftsIntensity: 0,
  treesAmplitude: 0.005,
  treesRotation: 10,
  treesSpeed: 1,
  treesWave: [0.1, 0.01, 0.11],
  thunderboltCollection: "",
  thunderboltDuration: 0,
  thunderboltPeriod: 0,
  waterIntensity: 1,
  windDirection: 0,
  windSpeed: 0,
};

/**
 * Engine defaults for the descriptor keys a manual keyframe does not set, used when it was not seeded from a weather.
 */
const MANUAL_DESCRIPTOR_REST: Pick<
  WeatherDescriptor,
  | "ambient"
  | "isSunFixed"
  | "sunAzimuth"
  | "hemiVibrance"
  | "hemiContrast"
  | "wetSurfaceFactor"
  | "volumetricIntensityFactor"
  | "volumetricDistanceFactor"
  | "bloomThreshold"
  | "bloomExposure"
  | "bloomSkyIntensity"
> = {
  ambient: null,
  bloomExposure: 3,
  bloomSkyIntensity: 0.6,
  bloomThreshold: 3.5,
  hemiContrast: 1,
  hemiVibrance: 1,
  isSunFixed: false,
  sunAzimuth: 0,
  volumetricDistanceFactor: 1,
  volumetricIntensityFactor: 1,
  wetSurfaceFactor: 0,
};

/**
 * Descriptor keys that are never null.
 */
const DESCRIPTOR_REQUIRED_KEYS: ReadonlySet<string> = new Set([
  "time",
  "skyTexture",
  "skyTextureEnv",
  "cloudsTexture",
  "isSunFixed",
  "skyColor",
  "cloudsColor",
  "fogColor",
  "rainColor",
  "hemiColor",
  "sunColor",
  "ambientColor",
  "treeWave",
]);

/**
 * Converts a manual keyframe to the descriptor the engine would load.
 *
 * @param manual - Manual keyframe.
 * @param time - Time of day in seconds since midnight.
 * @param base - Descriptor it was seeded from, which supplies the keys it does not set, or null for the engine's
 *   defaults.
 * @returns The descriptor, with the sun's direction built as `setHP` does.
 */
export function toLevelManualDescriptor(
  manual: ILevelManualWeather,
  time: number,
  base: Nullable<WeatherDescriptor>
): WeatherDescriptor {
  return {
    ...(base ?? MANUAL_DESCRIPTOR_REST),
    ambientColor: [...manual.ambientColor],
    cloudsColor: [...manual.cloudsColor],
    cloudsRotation: toRadians(manual.cloudsRotation),
    cloudsTexture: manual.cloudsTexture,
    farPlane: manual.farPlane,
    fogColor: [...manual.fogColor],
    fogDensity: manual.fogDensity,
    fogDistance: manual.fogDistance,
    hemiColor: [...manual.hemisphereColor],
    rainColor: [...manual.rainColor],
    rainDensity: saturate(manual.rainDensity),
    skyColor: [...manual.skyColor],
    skyRotation: toRadians(manual.skyRotation),
    skyTexture: manual.skyTexture,
    // An unchanged sky keeps its own irradiance cube, whose name may not follow the suffix.
    skyTextureEnv:
      base?.skyTexture === manual.skyTexture ? base.skyTextureEnv : `${manual.skyTexture}${ENVIRONMENT_SUFFIX}`,
    sunColor: [...manual.sunColor],
    sunDirection: toDirection({ heading: toRadians(manual.sunAltitude), pitch: toRadians(manual.sunLongitude) }),
    time: Math.round(time),
    treeAmplitude: manual.treesAmplitude,
    treeRotation: manual.treesRotation,
    treeSpeed: manual.treesSpeed,
    treeWave: [...manual.treesWave],
    // Without a collection the engine loads zeros for the period and duration.
    thunderboltCollection: manual.thunderboltCollection || null,
    thunderboltDuration: manual.thunderboltCollection ? manual.thunderboltDuration : 0,
    thunderboltPeriod: manual.thunderboltCollection ? manual.thunderboltPeriod : 0,
    waterIntensity: manual.waterIntensity,
    sun: manual.sun || null,
    sunShaftsIntensity: manual.sunShaftsIntensity,
    windDirection: toRadians(manual.windDirection),
    windSpeed: manual.windSpeed,
  };
}

/**
 * Converts the current weather to a manual keyframe that shows the same.
 *
 * The sun's angles are read back from its direction, as `getHP` does.
 *
 * @param current - Current mix of the renderer's weather, as one keyframe.
 * @returns The manual keyframe, with zero for numbers the renderer could not write.
 */
export function toLevelManualWeather(current: WeatherDescriptor): ILevelManualWeather {
  return {
    ...toSunAngles(current.sunDirection ? toTriple(current.sunDirection) : [0, -1, 0]),
    ambientColor: toTriple(current.ambientColor),
    cloudsColor: [
      current.cloudsColor[0] ?? 0,
      current.cloudsColor[1] ?? 0,
      current.cloudsColor[2] ?? 0,
      current.cloudsColor[3] ?? 0,
    ],
    cloudsRotation: toDegrees(current.cloudsRotation ?? 0),
    cloudsTexture: current.cloudsTexture,
    farPlane: current.farPlane ?? 0,
    fogColor: toTriple(current.fogColor),
    fogDensity: current.fogDensity ?? 0,
    fogDistance: current.fogDistance ?? 0,
    hemisphereColor: [
      current.hemiColor[0] ?? 0,
      current.hemiColor[1] ?? 0,
      current.hemiColor[2] ?? 0,
      current.hemiColor[3] ?? 0,
    ],
    rainColor: toTriple(current.rainColor),
    rainDensity: current.rainDensity ?? 0,
    skyColor: toTriple(current.skyColor),
    skyRotation: toDegrees(current.skyRotation ?? 0),
    skyTexture: current.skyTexture,
    sunColor: toTriple(current.sunColor),
    treesAmplitude: current.treeAmplitude ?? 0,
    treesRotation: current.treeRotation ?? 0,
    treesSpeed: current.treeSpeed ?? 0,
    treesWave: toTriple(current.treeWave),
    thunderboltCollection: current.thunderboltCollection ?? "",
    thunderboltDuration: current.thunderboltDuration ?? 0,
    thunderboltPeriod: current.thunderboltPeriod ?? 0,
    waterIntensity: current.waterIntensity ?? 0,
    sun: current.sun ?? "",
    sunShaftsIntensity: current.sunShaftsIntensity ?? 0,
    windDirection: toDegrees(current.windDirection ?? 0),
    windSpeed: current.windSpeed ?? 0,
  };
}

/**
 * Reads a stored manual keyframe, or returns null when any field is malformed.
 */
export function readLevelManualWeather(stored: unknown): Nullable<ILevelManualWeather> {
  if (typeof stored !== "object" || stored === null) {
    return null;
  }

  const record: Record<string, unknown> = stored as Record<string, unknown>;
  const read: Record<string, unknown> = {};

  for (const [key, fallback] of Object.entries(DEFAULT_LEVEL_MANUAL_WEATHER)) {
    const value: unknown = record[key];
    const isRead: boolean = Array.isArray(fallback)
      ? Array.isArray(value) && value.length === fallback.length && value.every(isFiniteNumber)
      : typeof fallback === "string"
        ? typeof value === "string"
        : isFiniteNumber(value);

    if (!isRead) {
      return null;
    }

    read[key] = value;
  }

  return read as unknown as ILevelManualWeather;
}

/**
 * Reads a stored weather descriptor, or returns null when any key is malformed.
 */
export function readLevelManualBase(stored: unknown): Nullable<WeatherDescriptor> {
  if (typeof stored !== "object" || stored === null || Array.isArray(stored)) {
    return null;
  }

  const record: Record<string, unknown> = stored as Record<string, unknown>;
  const template: WeatherDescriptor = toLevelManualDescriptor(DEFAULT_LEVEL_MANUAL_WEATHER, 0, null);

  for (const [key, expected] of Object.entries(template)) {
    const value: unknown = record[key];
    const isRead: boolean =
      value === null
        ? !DESCRIPTOR_REQUIRED_KEYS.has(key)
        : Array.isArray(expected)
          ? Array.isArray(value) &&
            value.length === expected.length &&
            value.every((it: unknown) => it === null || isFiniteNumber(it))
          : expected === null
            ? typeof value === "string"
            : typeof value === typeof expected && (typeof value !== "number" || Number.isFinite(value));

    if (!isRead) {
      return null;
    }
  }

  return record as unknown as WeatherDescriptor;
}

/**
 * Returns the angles that place the manual sun where a level was compiled with it.
 *
 * @param direction - Direction the level's sunlight travels, in the level's own axes.
 * @returns `sun_altitude` and `sun_longitude` in degrees, or null without a direction.
 */
export function toLevelManualSun(
  direction: Nullable<Vector3d>
): Nullable<Pick<ILevelManualWeather, "sunAltitude" | "sunLongitude">> {
  const { x, y, z }: IPoint3 = toPoint3(direction);
  const length: number = Math.hypot(x, y, z);

  if (!length) {
    return null;
  }

  return toSunAngles([x / length, y / length, z / length]);
}

/**
 * Returns the heading and pitch of a sun direction in degrees, as `getHP` does.
 */
function toSunAngles(direction: TVector3): Pick<ILevelManualWeather, "sunAltitude" | "sunLongitude"> {
  const { heading, pitch } = toHeadingPitch(direction);

  return { sunAltitude: toDegrees(heading), sunLongitude: toDegrees(pitch) };
}

function toTriple(value: readonly [Nullable<number>, Nullable<number>, Nullable<number>]): TVector3 {
  return [value[0] ?? 0, value[1] ?? 0, value[2] ?? 0];
}

function isFiniteNumber(value: unknown): boolean {
  return typeof value === "number" && Number.isFinite(value);
}
