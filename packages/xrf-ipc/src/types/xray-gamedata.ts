// Auto-generated rust bindings. Do not edit it manually.

/** Check of a verification, serialized and parsed by its display name. */
export enum EGamedataVerificationType {
  /** Files of one source that the engine cannot reach. */
  COLLISIONS = "collisions",
  /** Declared sources the run could not open, and archived files outside the gamedata directory. */
  COVERAGE = "coverage",
  ANIMATIONS = "animations",
  /** Dialogs as the engine opens them, and the characters, profiles, info portions and logic sections offering them. */
  DIALOGS = "dialogs",
  /** Configs the engine reads under `configs\environment`, and the textures of their keyframes. */
  ENVIRONMENT = "environment",
  /** Info portions named by configs, dialogs, spawned objects and scripts, and whether each one read is also given. */
  INFO_PORTIONS = "info-portions",
  LEVELS = "levels",
  LTX = "ltx",
  /** Game material library, and the names that the engine, configs and spawn objects look up in it. */
  MATERIALS = "materials",
  MESHES = "meshes",
  PARTICLES = "particles",
  PARTICLES_USAGE = "particles-usage",
  SCRIPTS = "scripts",
  SHADERS = "shaders",
  SOUNDS = "sounds",
  SPAWNS = "spawns",
  TEXTURES = "textures",
  WEAPONS = "weapons",
}

/** Every `EGamedataVerificationType` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type GamedataVerificationType = `${EGamedataVerificationType}`;
