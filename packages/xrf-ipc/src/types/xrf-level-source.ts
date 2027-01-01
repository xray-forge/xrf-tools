// Auto-generated rust bindings. Do not edit it manually.

import { LevelEnvModifier } from "#/types/xray-level";
import { GameVertexId, SpawnId } from "#/types/xray-spawn";
import { XrayEngine, XrayEngineResolution } from "#/types/xrf-engine-target";
import {
  EnvironmentFinding,
  LevelWeather,
  SunPosition,
  ThunderboltCollection,
  WeatherCycleKind,
  WeatherDescriptor,
} from "#/types/xrf-environment";
import { Vector3d } from "#/types/xrf-math";
import { XrayRoots } from "#/types/xrf-vfs";
import { SectorOutline, VisualBounds } from "#/types/xrf-visual";

/** Change event name of the collision form part. */
export const LEVEL_COLLISION_FORM_PART = "collisionForm" as const;

/** Change event name of the collision part. */
export const LEVEL_COLLISION_PART = "collision" as const;

/** Change event name of the console defaults part. */
export const LEVEL_CONSOLE_PART = "console" as const;

/** Change event name of the grass part. */
export const LEVEL_DETAILS_PART = "details" as const;

/** Change event name of the environment part. */
export const LEVEL_ENVIRONMENT_PART = "environment" as const;

/** Change event name of the render geometry part. */
export const LEVEL_GEOMETRY_PART = "geometry" as const;

/** Change event name of the graph part. */
export const LEVEL_GRAPH_PART = "graph" as const;

/** Change event name of the lights part. */
export const LEVEL_LIGHTS_PART = "lights" as const;

/** Change event name of the map part. */
export const LEVEL_MAP_PART = "levelMap" as const;

/** Change event name of the object motions part. */
export const LEVEL_OBJECT_MOTIONS_PART = "objectMotions" as const;

/** Change event name of the placements part. */
export const LEVEL_PLACEMENTS_PART = "placements" as const;

/** Change event name of the sections part. */
export const LEVEL_SECTIONS_PART = "sections" as const;

/** Change event name of the spawn part. */
export const LEVEL_SPAWN_PART = "spawn" as const;

/** Change event name of the spawned visuals part. */
export const LEVEL_SPAWN_VISUALS_PART = "spawnVisuals" as const;

/** Change event name of the start part. */
export const LEVEL_START_PART = "start" as const;

/** Change event name of the surfaces part. */
export const LEVEL_SURFACES_PART = "surfaces" as const;

/** Change event name of the textures part. */
export const LEVEL_TEXTURES_PART = "textures" as const;

/** Change event name of the weather part. */
export const LEVEL_WEATHER_PART = "weather" as const;

/** Entry of a catalog cycle or effect in a list. */
export type EnvironmentCycleEntry = {
  name: string;
  file: string;
  kind: WeatherCycleKind;
  keyframes: number;
  /** Number of findings in its config. */
  findings: number;
};

/**
 * Console lighting, exposure and colour settings: the installation's `user.ltx` over the shipped defaults (the
 * extended tree's `default_controls.ltx`). `None` leaves a setting to the engine.
 */
export type LevelConsoleDefaults = {
  /** Whether the game ships console defaults. */
  isShipped: boolean;
  /** `r2_tonemap`. */
  isTonemapped: boolean | null;
  /** `r2_tonemap_amount`, `r2_tonemap_middlegray`, `r2_tonemap_lowlum` and `r2_tonemap_adaptation`. */
  tonemapAmount: number | null;
  tonemapMiddleGray: number | null;
  tonemapLowLuminance: number | null;
  tonemapAdaptation: number | null;
  /** `r2_sun_lumscale`, `r2_sun_lumscale_hemi` and `r2_sun_lumscale_amb`. */
  sunScale: number | null;
  hemiScale: number | null;
  ambientScale: number | null;
  /** `r__exposure`, `r__gamma`, `r__saturation` and `r__color_grading`. */
  imageExposure: number | null;
  imageGamma: number | null;
  imageSaturation: number | null;
  colorGrading: [number | null, number | null, number | null] | null;
  /** `r2_ls_bloom_threshold`, `r2_ls_bloom_kernel_g` and `r2_ls_bloom_kernel_scale`. */
  bloomThreshold: number | null;
  bloomRadius: number | null;
  bloomStrength: number | null;
};

/** Compiled level found in the roots. */
export type LevelEntry = {
  /** Level name, its directory under `levels`. */
  name: string;
  /** Engine identity used to open the level. */
  logicalPath: string;
  /** Whether `level.geom` exists beside the bundle; without it the level draws nothing. */
  hasGeometry: boolean;
};

/** Ground a level map covers in engine space, the corners of `bound_rect`. */
export type LevelMapArea = {
  /** Minimum `x`. */
  minX: number | null;
  minZ: number | null;
  /** Maximum `x`. */
  maxX: number | null;
  maxZ: number | null;
};

/** PDA map placement from `[level_map]` in the level's `level.ltx`. */
export type LevelMapDescription = {
  /** Ground the map covers (`bound_rect`). */
  area: LevelMapArea;
  /** Map texture (`texture`), if named. */
  texture: string | null;
};

/** Every `kind` the `LevelSource` union is told apart by, so a switch or a comparison names one. */
export enum ELevelSource {
  /** Compiled level directory on disk. */
  DIRECTORY = "directory",
  /** Level in the mounted roots, by engine identity. */
  ASSET = "asset",
}

/** Location a compiled level is read from. */
export type LevelSource =
  /** Compiled level directory on disk. */
  | { kind: "directory"; path: string }
  /** Level in the mounted roots, by engine identity. */
  | { kind: "asset"; logicalPath: string };

/** Spawned object data the viewer shows beyond position: ids and custom data. */
export type LevelSpawnObjectDetails = {
  /** Id in the game's built spawn, unique there. */
  spawnId: SpawnId;
  /** Game graph vertex; `None` without an abstract part, or while the game's spawn build has not placed the object. */
  gameVertexId: GameVertexId | null;
  /** Level graph vertex on the AI map, if any. */
  levelVertexId: number | null;
  /** Script `custom_data`; empty when absent. */
  customData: string;
};

/**
 * Reason a new game releases a spawned object before the actor first enters its level, as the extended
 * tree's `game_setup.script` does.
 */
export enum ELevelSpawnRelease {
  /** Removed outright by `[remove_objects]` in `configs/plugins/new_game_setup.ltx`. */
  REMOVE_OBJECTS = "removeObjects",
  /**
   * Replaced by a script-placed item via `[replace_items]` in `configs/items/settings/dynamic_item_spawn.ltx`; the
   * viewer does not place the replacement.
   */
  REPLACE_ITEMS = "replaceItems",
}

/** Every `ELevelSpawnRelease` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelSpawnRelease = `${ELevelSpawnRelease}`;

/** Camera start of a level in renderer space, at an actor's eye. */
export type LevelStart = {
  /** Camera position. */
  position: Vector3d;
  /** Horizontal view direction. */
  direction: Vector3d;
};

/** Sun xrLC compiled the level with, from the light chunk. */
export type LevelSunDescription = {
  /** Light direction in level axes. */
  direction: Vector3d;
  /** Diffuse colour as compiled. */
  color: [number | null, number | null, number | null];
};

/** Texture named by a level's shader table, and its resolution. */
export type LevelTextureReference = {
  /** Reference as the shader table spells it. */
  reference: string;
  /** Resolved file, or `None` when the roots hold nothing. */
  logicalPath: string | null;
};

/** Cycle or effect as the engine loads it, with its config findings. */
export type LevelWeatherCycle = {
  name: string;
  file: string;
  kind: WeatherCycleKind;
  /** Keyframes sorted by time, excluding names the engine refuses. */
  keyframes: Array<WeatherDescriptor>;
  findings: Array<EnvironmentFinding>;
};

/** Weather of the open level as its engine loads it. */
export type LevelWeatherDescription = {
  engine: XrayEngine;
  /** Resolved `weathers` of the level. */
  weather: LevelWeather;
  /** Resolved cycles the game has, in offer order. */
  offered: Array<LevelWeatherCycle>;
  /** Cycle a viewer starts in (`LevelEnvironment::get_start_cycle`); `None` when the game has no cycle. */
  startCycle: string | null;
  /** Every cycle of the game. */
  cycles: Array<EnvironmentCycleEntry>;
  /** Every weather effect, played over a cycle. */
  effects: Array<LevelWeatherCycle>;
  /** Every thunderbolt collection of the game. */
  thunderboltCollections: Array<ThunderboltCollection>;
  /** Sun position table of the extended engine, midnight first; `None` on the vanilla engine. */
  sunTable: Array<SunPosition> | null;
  /** Level-local overrides from `level.env_mod`; empty when absent. */
  modifiers: Array<LevelEnvModifier>;
  /** Every sky texture the cycles and effects name. */
  skies: Array<LevelWeatherTexture>;
  /** Every clouds texture the cycles and effects name. */
  clouds: Array<LevelWeatherTexture>;
  /**
   * Every lens flare a keyframe can name by `sun`: `suns.ltx` sections, plus any `system.ltx` section on the vanilla
   * engine.
   */
  suns: Array<string>;
};

/** Weather texture named by the game's cycles and effects. */
export type LevelWeatherTexture = {
  /** Reference and its resolution in the level's texture scope. */
  texture: LevelTextureReference;
  /** Number of cycle and effect keyframes naming the texture. */
  uses: number;
};

/**
 * Open level as a viewer shows it. Data read from other files has its own queries (`describe_start`,
 * `describe_level_map`, `describe_surfaces`, `describe_textures`).
 */
export type SelectedLevelDescription = {
  source: LevelSource;
  /** Roots the level and its textures resolved in, centred on the level. */
  roots: XrayRoots;
  /** Engine for engine-dependent behaviour, and the reason for it. */
  engine: XrayEngineResolution;
  /** Compiler version from the header. */
  xrlcVersion: number;
  /** Compiler quality from the header. */
  xrlcQuality: number;
  /** Declared visuals, including hierarchy inner nodes. */
  visuals: number;
  /** Visuals that draw themselves, the hierarchy leaves. */
  drawables: number;
  /** Shader table entries, each a shader and its textures. */
  shaderEntries: number;
  /** Portals joining sectors. */
  portals: number;
  /** Placed lights, the sun included. */
  lights: number;
  /** Sun light the baked occlusion was computed for, if the level names one. */
  sun: LevelSunDescription | null;
  /** Sector outlines from the visuals. */
  sectors: Array<SectorOutline>;
  /** Combined sector bounds, used to frame the camera. */
  bounds: VisualBounds | null;
};

/** File of a level that is there and does not read, so what it holds is left out. */
export type UnreadableLevelFile = {
  /** Name of the file in the level's directory. */
  name: string;
  reason: string;
};
