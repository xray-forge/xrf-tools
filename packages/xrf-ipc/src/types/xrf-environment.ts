// Auto-generated rust bindings. Do not edit it manually.

/** Metres a second for one unit of the extended engine's `wind_velocity`. */
export const WEATHER_EXTENDED_WIND_SPEED: number = 0.02;

/** One problem with a game's environment configs, placed at the file, section and key it is about. */
export type EnvironmentFinding = {
  rule: EnvironmentRule;
  /** The config it is in, as a logical path. */
  file: string;
  /** The section it is in, where it is about one. */
  section: string | null;
  /** The key it is about, where it is about one. */
  key: string | null;
  message: string;
};

/** Kind of problem a finding reports. */
export enum EEnvironmentRule {
  /** The engine refuses to load it, or loads it as something other than what is written. */
  ENGINE = "engine",
  /** A section names another the engine cannot find. */
  REFERENCE = "reference",
  /**
   * The engine loads it, but it is likely a mistake: a value the engine clamps or warns about with `! Invalid`, or
   * uneven lists that it pairs item by item. Problems in a definition the engine never loads count here too.
   */
  CONVENTION = "convention",
}

/** Every `EEnvironmentRule` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EnvironmentRule = `${EEnvironmentRule}`;

/**
 * The cycles a level can play: the `weathers` condlist of its `game.ltx` section, resolved against
 * `dynamic_weather_graphs.ltx` as the game's weather script does.
 */
export type LevelWeather = {
  level: string;
  /** The `weathers` key as written, `[default]` where the level writes none. */
  key: string;
  /** Every cycle the key can play, in the order its branches and graphs list them. */
  options: Array<LevelWeatherOption>;
};

/** One cycle a level can play, with the graph and state that pick it. */
export type LevelWeatherOption = {
  /** The cycle, under `environment\weathers`. */
  cycle: string;
  /** The graph that plays it, or `atmosfear`; `None` for a cycle the level names itself. */
  graph: string | null;
  /** The state of the graph or of Atmosfear that plays it, such as `clear` or `rain`. */
  state: string | null;
};

/** The sun's position at one hour of the extended engine's sun table, in degrees, under the table's own names. */
export type SunPosition = {
  /** `sun_altitude`, which `setHP` takes as the heading. */
  altitude: number | null;
  /** `sun_longitude`, which `setHP` takes as the pitch. */
  longitude: number | null;
};

/**
 * Section of `thunderbolt_collections.ltx` (`SThunderboltCollection`): the bolts of a keyframe, one picked at random
 * for each strike.
 *
 * The key of each line names a bolt; its value is not read.
 */
export type ThunderboltCollection = {
  name: string;
  /** The config, as a logical path. */
  file: string;
  /** The bolts' `thunderbolts.ltx` sections, in the order written. */
  thunderbolts: Array<string>;
};

/** A cycle or effect by its kind and name. */
export type WeatherCycleId = {
  kind: WeatherCycleKind;
  /** The file's name without its extension. */
  name: string;
};

/** The list the engine keeps a cycle in. */
export enum EWeatherCycleKind {
  /** Day under `environment\weathers`, played by `set_weather` (`load_weathers`). */
  CYCLE = "cycle",
  /**
   * Effect under `environment\weather_effects`, played over a cycle by `start_weather_fx` (`load_weather_effects`).
   * The engine adds a keyframe of its own at midnight on either end.
   */
  EFFECT = "effect",
}

/** Every `EWeatherCycleKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type WeatherCycleKind = `${EWeatherCycleKind}`;

/**
 * One keyframe as the engine holds it after `CEnvDescriptor::load`: angles in radians, the clouds' colour scaled by
 * its multiplier, the sun's direction computed, and a default for every key the section leaves out.
 */
export type WeatherDescriptor = {
  /** Seconds since midnight, `exec_time`. */
  time: number;
  skyTexture: string;
  /** `sky_texture` with `#small`, the irradiance cube bound beside it. */
  skyTextureEnv: string;
  skyColor: [number | null, number | null, number | null];
  /** Radians. */
  skyRotation: number | null;
  cloudsTexture: string;
  /** The colour scaled by half the fifth component, the alpha as written. */
  cloudsColor: [number | null, number | null, number | null, number | null];
  /** Radians. */
  cloudsRotation: number | null;
  farPlane: number | null;
  fogColor: [number | null, number | null, number | null];
  fogDensity: number | null;
  fogDistance: number | null;
  /** Clamped to 0 to 1. */
  rainDensity: number | null;
  rainColor: [number | null, number | null, number | null];
  /** Metres a second. */
  windSpeed: number | null;
  /** Radians. */
  windDirection: number | null;
  hemiColor: [number | null, number | null, number | null, number | null];
  sunColor: [number | null, number | null, number | null];
  ambientColor: [number | null, number | null, number | null];
  /** The ambient's section, if the keyframe names one. */
  ambient: string | null;
  /** The lens flare's section, if the keyframe names one. */
  sun: string | null;
  /** The sun's direction from the keyframe's angles; `None` on the extended engine where the keyframe writes none. */
  sunDirection: [number | null, number | null, number | null] | null;
  /**
   * Whether the vanilla engine reads the sun from `sun_dir` instead of the two angles, which clears the descriptor's
   * `use_dynamic_sun_dir`.
   *
   * Only the weather editor's save reads that flag. The mixer follows `openxray.ltx`'s `dynamic_sun_dir` whatever the
   * keyframes write.
   */
  isSunFixed: boolean;
  /** Radians by which the vanilla engine turns its astronomical sun. */
  sunAzimuth: number | null;
  sunShaftsIntensity: number | null;
  waterIntensity: number | null;
  treeAmplitude: number | null;
  treeSpeed: number | null;
  treeRotation: number | null;
  treeWave: [number | null, number | null, number | null];
  /** The collection's section, if the keyframe names one. */
  thunderboltCollection: string | null;
  /** Seconds, zero without a collection. */
  thunderboltPeriod: number | null;
  /** Seconds, zero without a collection. */
  thunderboltDuration: number | null;
  hemiVibrance: number | null;
  hemiContrast: number | null;
  wetSurfaceFactor: number | null;
  volumetricIntensityFactor: number | null;
  volumetricDistanceFactor: number | null;
  bloomThreshold: number | null;
  bloomExposure: number | null;
  bloomSkyIntensity: number | null;
};
