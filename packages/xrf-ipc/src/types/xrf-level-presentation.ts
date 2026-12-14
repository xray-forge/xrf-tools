// Auto-generated rust bindings. Do not edit it manually.

import { LevelSpawnRelease } from "#/types/xrf-level-source";
import { Vector3d } from "#/types/xrf-math";
import { RenderHelperIcon } from "#/types/xrf-renderer-contract";
import { ClsId } from "#/types/xrf-spawn";
import { VisualTransform } from "#/types/xrf-visual";

/** Change event name of the AI map part. */
export const LEVEL_AI_MAP_PART = "aiMap" as const;

/** Change event name of the hemisphere lighting part. */
export const LEVEL_HEMI_PART = "hemi" as const;

/** Every level object kind, in `LevelObjectKind` order. */
export const LEVEL_OBJECT_KINDS: Array<LevelObjectKindEntry> = [
  {
    color: "#26a69a",
    drawDistance: 200.0,
    group: "spawned",
    icon: null,
    isDrawn: true,
    isHelpedByDefault: false,
    kind: "props",
    label: "Props",
  },
  {
    color: "#4db6ac",
    drawDistance: 200.0,
    group: "spawned",
    icon: null,
    isDrawn: true,
    isHelpedByDefault: false,
    kind: "items",
    label: "Items",
  },
  {
    color: "#00897b",
    drawDistance: 200.0,
    group: "spawned",
    icon: null,
    isDrawn: true,
    isHelpedByDefault: false,
    kind: "weapons",
    label: "Weapons",
  },
  {
    color: "#80cbc4",
    drawDistance: 200.0,
    group: "spawned",
    icon: null,
    isDrawn: true,
    isHelpedByDefault: false,
    kind: "lamps",
    label: "Lamps",
  },
  {
    color: "#f06292",
    drawDistance: 300.0,
    group: "characters",
    icon: "actorStart",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "actor",
    label: "Actor start",
  },
  {
    color: "#e040fb",
    drawDistance: 300.0,
    group: "characters",
    icon: "stalker",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "stalkers",
    label: "Stalkers",
  },
  {
    color: "#ab47bc",
    drawDistance: 300.0,
    group: "characters",
    icon: "creature",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "creatures",
    label: "Creatures",
  },
  {
    color: "#ce93d8",
    drawDistance: 300.0,
    group: "characters",
    icon: "trader",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "traders",
    label: "Traders",
  },
  {
    color: "#ba68c8",
    drawDistance: 300.0,
    group: "characters",
    icon: "squad",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "squads",
    label: "Squads",
  },
  {
    color: "#ff9800",
    drawDistance: 600.0,
    group: "volumes",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "smartTerrains",
    label: "Smart terrains",
  },
  {
    color: "#2196f3",
    drawDistance: 250.0,
    group: "volumes",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "restrictors",
    label: "Restrictors",
  },
  {
    color: "#f44336",
    drawDistance: 250.0,
    group: "volumes",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "anomalies",
    label: "Anomalies",
  },
  {
    color: "#4caf50",
    drawDistance: 600.0,
    group: "volumes",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "levelChangers",
    label: "Level changers",
  },
  {
    color: "#a1887f",
    drawDistance: 150.0,
    group: "volumes",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "climbables",
    label: "Ladders",
  },
  {
    color: "#00bcd4",
    drawDistance: 150.0,
    group: "covers",
    icon: "smartCover",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "smartCovers",
    label: "Smart covers",
  },
  {
    color: "#ffeb3b",
    drawDistance: 250.0,
    group: "paths",
    icon: "patrolPoint",
    isDrawn: false,
    isHelpedByDefault: true,
    kind: "patrols",
    label: "Patrols",
  },
  {
    color: "#e0e0e0",
    drawDistance: 150.0,
    group: "navigation",
    icon: "graphPoint",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "graphPoints",
    label: "Graph points",
  },
  {
    color: "#b39ddb",
    drawDistance: 150.0,
    group: "placements",
    icon: "particles",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "staticParticles",
    label: "Static particles",
  },
  {
    color: "#80deea",
    drawDistance: 150.0,
    group: "placements",
    icon: "sound",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "staticSounds",
    label: "Static sounds",
  },
  {
    color: "#4dd0e1",
    drawDistance: 150.0,
    group: "placements",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "soundEnvironments",
    label: "Sound environments",
  },
  {
    color: "#9575cd",
    drawDistance: 150.0,
    group: "placements",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "fogVolumes",
    label: "Fog volumes",
  },
  {
    color: "#7e57c2",
    drawDistance: 150.0,
    group: "placements",
    icon: null,
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "envModifiers",
    label: "Weather modifiers",
  },
  {
    color: "#9fa8da",
    drawDistance: 150.0,
    group: "placements",
    icon: "respawnPoint",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "respawnPoints",
    label: "Respawn points",
  },
  {
    color: "#fff3c4",
    drawDistance: 200.0,
    group: "lights",
    icon: "light",
    isDrawn: false,
    isHelpedByDefault: false,
    kind: "lights",
    label: "Lights",
  },
];

/** Change event name of the particles part. */
export const LEVEL_PARTICLES_PART = "particles" as const;

/** Helper kind bit, after the kind table's, toggling sound emitter spheres at minimum and maximum distance. */
export const LEVEL_SOUND_EMITTERS_HELPER_KIND: number = 24;

/** Change event name of the sound files part. */
export const LEVEL_SOUND_FILES_PART = "soundFiles" as const;

/** Discrete thing placed in a level: kind, transform, parent and source data. */
export type LevelObject = {
  id: LevelObjectId;
  kind: LevelObjectKind;
  name: string;
  /** `XFORM` in renderer space; shapes are relative to it. */
  transform: VisualTransform;
  /** Parent object, listed before it, as a path is for its points. */
  parent: LevelObjectId | null;
  /** Spawn data, for spawned objects. */
  spawn: LevelObjectSpawn | null;
  /** Covered space, for logic volumes. */
  volume: LevelObjectVolume | null;
  /** Points and links, for patrol paths. */
  patrol: LevelObjectPatrol | null;
  /** Spawn data, for patrol points. */
  patrolPoint: LevelObjectPatrolPoint | null;
  /** Companion file data, for placements. */
  placement: LevelObjectPlacement | null;
  /** Bundle data, for static lights. */
  light: LevelObjectLight | null;
};

/** Family of level object kinds, used for nesting in the Outliner and Show popover. */
export enum ELevelObjectGroup {
  /** Spawn objects drawn as models. */
  SPAWNED = "spawned",
  /** Spawned characters drawn as nothing: actor start, stalkers, creatures, traders and squads. */
  CHARACTERS = "characters",
  /** Logic volumes: smart terrains, restrictors, anomalies, level changers and ladders. */
  VOLUMES = "volumes",
  /** Smart covers. */
  COVERS = "covers",
  /** Patrol paths and their points. */
  PATHS = "paths",
  /** Game graph points. */
  NAVIGATION = "navigation",
  /**
   * Companion file placements: particles, static sounds, sound environments, fog volumes, environment modifiers and
   * respawn points.
   */
  PLACEMENTS = "placements",
  /** Static lights. */
  LIGHTS = "lights",
}

/** Every `ELevelObjectGroup` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelObjectGroup = `${ELevelObjectGroup}`;

/** Every `source` the `LevelObjectId` union is told apart by, so a switch or a comparison names one. */
export enum ELevelObjectId {
  /** Spawn object by index. */
  SPAWN = "spawn",
  /** Patrol path starting on the level, by index in spawn order. */
  PATROL = "patrol",
  /** Patrol point by index along its path. */
  PATROL_POINT = "patrolPoint",
  /** Game graph vertex on the level, by id. */
  GRAPH_POINT = "graphPoint",
  /** Companion file record by index. */
  PLACEMENT = "placement",
  /** Static light by index in the bundle. */
  LIGHT = "light",
}

/**
 * Level object id while the level is open, derived from its source; used by selection, picks, the Outliner and
 * helpers.
 */
export type LevelObjectId =
  /** Spawn object by index. */
  | { source: "spawn"; index: number }
  /** Patrol path starting on the level, by index in spawn order. */
  | { source: "patrol"; path: number }
  /** Patrol point by index along its path. */
  | { source: "patrolPoint"; path: number; point: number }
  /** Game graph vertex on the level, by id. */
  | { source: "graphPoint"; vertex: number }
  /** Companion file record by index. */
  | { source: "placement"; file: LevelPlacementFile; index: number }
  /** Static light by index in the bundle. */
  | { source: "light"; index: number };

/** Level object kind, by which the viewer lists, shows and draws helpers. */
export enum ELevelObjectKind {
  PROPS = "props",
  ITEMS = "items",
  WEAPONS = "weapons",
  LAMPS = "lamps",
  /** Actor start. */
  ACTOR = "actor",
  STALKERS = "stalkers",
  /** Monsters, crows and phantoms. */
  CREATURES = "creatures",
  TRADERS = "traders",
  SQUADS = "squads",
  SMART_TERRAINS = "smartTerrains",
  RESTRICTORS = "restrictors",
  /** Anomalous and torrid zones. */
  ANOMALIES = "anomalies",
  LEVEL_CHANGERS = "levelChangers",
  /** Ladders. */
  CLIMBABLES = "climbables",
  SMART_COVERS = "smartCovers",
  /** Patrol paths and their points. */
  PATROLS = "patrols",
  /** Game graph vertices on the level. */
  GRAPH_POINTS = "graphPoints",
  /** Single-player particle systems from `level.ps_static`. */
  STATIC_PARTICLES = "staticParticles",
  /** Static sounds from `level.snd_static`. */
  STATIC_SOUNDS = "staticSounds",
  /** Reverb environment boxes from `level.snd_env`. */
  SOUND_ENVIRONMENTS = "soundEnvironments",
  /** Volumetric fog boxes from `level.fog_vol`. */
  FOG_VOLUMES = "fogVolumes",
  /** Weather modifier spheres from `level.env_mod`. */
  ENV_MODIFIERS = "envModifiers",
  /** Multiplayer respawn points from `level.game`, unused in single player. */
  RESPAWN_POINTS = "respawnPoints",
  /** Static lights, the sun excluded. */
  LIGHTS = "lights",
}

/** Every `ELevelObjectKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelObjectKind = `${ELevelObjectKind}`;

/** Kind table row: the name, colour, icon and switches every view uses for a kind. */
export type LevelObjectKindEntry = {
  kind: LevelObjectKind;
  group: LevelObjectGroup;
  label: string;
  /** Helper colour, `#rrggbb` sRGB. */
  color: string;
  /** Icon drawn at objects that have no shape of their own. */
  icon: RenderHelperIcon | null;
  /** Camera distance in metres past which helpers fade out. */
  drawDistance: number | null;
  /** Whether objects have their own picture, toggled by the Visible switch. */
  isDrawn: boolean;
  /** Whether helpers are drawn by default. */
  isHelpedByDefault: boolean;
};

/**
 * Static light from the bundle (`CLight_DB::Load`): spot flag, colour and range in metres. Engines light spots as
 * points, ignoring the cone.
 */
export type LevelObjectLight = {
  isSpot: boolean;
  /** Linear diffuse colour as authored. */
  color: [number | null, number | null, number | null];
  range: number | null;
};

/** Patrol path points and the links between them. */
export type LevelObjectPatrol = {
  /** Point positions in renderer space, by index along the path. */
  points: Array<Vector3d>;
  /** Links between points, excluding those reaching past the points. */
  links: Array<LevelPatrolLink>;
};

/**
 * Patrol point spawn data beyond name and position: the flags logic schemes read, and its level and game graph
 * vertices.
 */
export type LevelObjectPatrolPoint = {
  flags: number;
  levelVertex: number;
  gameVertex: number;
};

/**
 * Companion file data of a placement: its shapes in renderer space relative to the object, none at a point, and its
 * file details.
 */
export type LevelObjectPlacement = {
  shapes: Array<LevelObjectShape>;
  details: LevelPlacementDetails;
};

/** Every `kind` the `LevelObjectShape` union is told apart by, so a switch or a comparison names one. */
export enum ELevelObjectShape {
  SPHERE = "sphere",
  /** Unit cube transformed by `axes` and moved to `center`. */
  BOX = "box",
}

/** Logic volume shape in renderer space relative to its object, as `CCF_Shape` tests it. */
export type LevelObjectShape =
  | { kind: "sphere"; center: Vector3d; radius: number | null }
  /** Unit cube transformed by `axes` and moved to `center`. */
  | { kind: "box"; axes: [Vector3d, Vector3d, Vector3d]; center: Vector3d };

/** Spawn data of a placed object: section, class, story id, release reason and visual. */
export type LevelObjectSpawn = {
  section: string;
  clsid: ClsId;
  /** Story id; `None` for `INVALID_STORY_ID`. */
  storyId: number | null;
  /** Reason a new game releases it, if any; released objects are drawn only on request. */
  release: LevelSpawnRelease | null;
  /** Visual index in the description; `None` when drawn as nothing. */
  visual: number | null;
};

/** Logic volume: shapes, restriction, and a level changer's destination. */
export type LevelObjectVolume = {
  /** Shapes in renderer space relative to the object; empty when the spawn gives none. */
  shapes: Array<LevelObjectShape>;
  restriction: LevelRestriction;
  /** Level changer destination, by name. */
  destination: string | null;
};

/** Every object of a level in source order, with the visuals they are drawn as, each listed once. */
export type LevelObjectsDescription = {
  visuals: Array<string>;
  objects: Array<LevelObject>;
};

/** Patrol link from a point: the target point index and its probability among the point's links. */
export type LevelPatrolLink = {
  from: number;
  to: number;
  weight: number | null;
};

/** Every `kind` the `LevelPlacementDetails` union is told apart by, so a switch or a comparison names one. */
export enum ELevelPlacementDetails {
  /** Planted particle system, by effect or group. */
  PARTICLES = "particles",
  /** Static sound (`SStaticSound`): sound, volume, frequency, and its windows of game hours, play length and pause. */
  SOUND = "sound",
  /** Reverb environment box: the environments outside and inside, by name. */
  SOUND_ENVIRONMENT = "soundEnvironment",
  /** Volumetric fog body: its profile under `$game_config$` and its obstacle count. */
  FOG_VOLUME = "fogVolume",
  /**
   * Environment modifier (`CEnvModifier`): its strength at the centre, fading to none at its radius, and the weather
   * values it pulls toward.
   */
  ENV_MODIFIER = "envModifier",
  /** Multiplayer respawn point: what it respawns, team, game type mask, and item preset (empty for others). */
  RESPAWN_POINT = "respawnPoint",
}

/** Placement data beyond position and shapes. */
export type LevelPlacementDetails =
  /** Planted particle system, by effect or group. */
  | { kind: "particles"; effect: string }
  /** Static sound (`SStaticSound`): sound, volume, frequency, and its windows of game hours, play length and pause. */
  | {
      kind: "sound";
      sound: string;
      volume: number | null;
      frequency: number | null;
      active: LevelSoundWindow;
      play: LevelSoundWindow;
      pause: LevelSoundWindow;
    }
  /** Reverb environment box: the environments outside and inside, by name. */
  | { kind: "soundEnvironment"; outer: string; inner: string }
  /** Volumetric fog body: its profile under `$game_config$` and its obstacle count. */
  | { kind: "fogVolume"; profile: string; obstacles: number }
  /**
   * Environment modifier (`CEnvModifier`): its strength at the centre, fading to none at its radius, and the weather
   * values it pulls toward.
   */
  | {
      kind: "envModifier";
      power: number | null;
      farPlane: number | null;
      fogColor: [number | null, number | null, number | null];
      fogDensity: number | null;
      ambient: [number | null, number | null, number | null];
      skyColor: [number | null, number | null, number | null];
      hemiColor: [number | null, number | null, number | null];
      affects: Array<string>;
    }
  /** Multiplayer respawn point: what it respawns, team, game type mask, and item preset (empty for others). */
  | { kind: "respawnPoint"; role: string; team: number; gameTypes: number; profile: string };

/** Companion file a placement is read from. */
export enum ELevelPlacementFile {
  /** `level.ps_static`. */
  PARTICLES = "particles",
  /** `level.snd_static`. */
  SOUNDS = "sounds",
  /** `level.snd_env`. */
  SOUND_ENVIRONMENTS = "soundEnvironments",
  /** `level.fog_vol`. */
  FOG_VOLUMES = "fogVolumes",
  /** `level.env_mod`. */
  ENV_MODIFIERS = "envModifiers",
  /** Respawn points of `level.game`. */
  RESPAWN_POINTS = "respawnPoints",
}

/** Every `ELevelPlacementFile` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelPlacementFile = `${ELevelPlacementFile}`;

/** Logic volume restriction (`RestrictionSpace::ERestrictorTypes`), with default and scripted kinds merged. */
export enum ELevelRestriction {
  /** No restriction. */
  NONE = "none",
  /** Keeps restricted objects out. */
  OUT = "out",
  /** Keeps restricted objects in. */
  IN = "in",
}

/** Every `ELevelRestriction` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type LevelRestriction = `${ELevelRestriction}`;

/**
 * Static sound window in milliseconds, compared against a clock by `SStaticSound`. Both ends zero mean the default:
 * all day, full length, looped without pause.
 */
export type LevelSoundWindow = {
  from: number;
  to: number;
};
