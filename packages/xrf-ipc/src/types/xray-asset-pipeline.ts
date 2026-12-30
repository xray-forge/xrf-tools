// Auto-generated rust bindings. Do not edit it manually.

import { LevelCompileStep, RayTraceDevice } from "#/types/xray-level-compiler";
import { JobSpan } from "#/types/xrf-job";

/** File that a run or its rule's source form did not take, with the reason. */
export type AssetRefusal = {
  path: string;
  reason: string;
};

/** Rule that converts a gamedata file, or a level's directory, into rawdata and back. */
export enum EAssetRule {
  /**
   * The same file on both sides: any kind without a source form, and a file that its form does not support or would
   * not give back.
   */
  KEPT = "kept",
  /** Game spawn, as a recipe naming the levels it is built from. */
  GAME_SPAWN = "gameSpawn",
  /** Level's directory, as the scene it is built from. */
  LEVEL = "level",
  /** Model, as the object it is exported from. */
  MODEL = "model",
  /** Particle library, as a directory of its effects and groups. */
  PARTICLES = "particles",
  /** Spawn of a game or a level, as a directory of its objects. */
  SPAWN = "spawn",
}

/** Every `EAssetRule` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AssetRule = `${EAssetRule}`;

/** Time a compile spent on the units of one rule. */
export type AssetRuleTiming = {
  /** Number of units settled. */
  units: number;
  /** Sum of the units' times. Units run on many threads at once, so this is not wall time. */
  duration: number;
  /** Unit that took longest; `None` when no unit settled. */
  slowest: string | null;
  /** Time of the slowest unit. */
  slowestDuration: number;
};

/** Counts of the files that one rule gave in a run. */
export type AssetTally = {
  written: number;
  /** Files that already had the right contents. */
  unchanged: number;
  /** Files of units left up to date, which were not built again. */
  current: number;
};

/** Result of a compile of a whole gamedata. */
export type GamedataCompileResult = {
  /** Number of gamedata files each rule gave. */
  rules: Partial<{ [key in AssetRule]: AssetTally }>;
  /** Rawdata files that were not compiled, and gamedata files that their directory did not give. */
  refused: Array<AssetRefusal>;
  /** Parts of the sources that a file was compiled without, each by the file it would be in. */
  incomplete: Array<AssetRefusal>;
  /** Gamedata files that no rawdata file gives, left in place. */
  orphans: Array<string>;
  /** Gamedata files that no rawdata file gives, deleted because the options asked to clean. */
  removed: Array<string>;
  /**
   * Units out of date but not selected to be built, each with what changed. The next compile of everything builds
   * them.
   */
  stale: Array<AssetRefusal>;
  /** Game spawns that replaced another one. Games saved with the old spawn no longer load. */
  replacedSpawns: Array<string>;
  /** Time spent per rule and per level part. */
  timings: GamedataCompileTimings;
};

/** Time a compile spent on the units of each rule and on each part of each level. */
export type GamedataCompileTimings = {
  /** Units of each rule except the levels, which are timed by part. */
  rules: Partial<{ [key in AssetRule]: AssetRuleTiming }>;
  /** Settled parts of the levels, in the order they started. */
  levelParts: Array<LevelPartTiming>;
};

/** Result of a decompile of a whole gamedata. */
export type GamedataDecompileResult = {
  /** Number of rawdata files each rule gave. */
  rules: Partial<{ [key in AssetRule]: AssetTally }>;
  /** Number of gamedata files left out by the options. */
  excluded: number;
  /** Gamedata files kept as they are because their source form would not give them back. */
  unconverted: Array<AssetRefusal>;
  /** Parts of converted files that their sources would not give back, each by the file it belongs to. */
  incomplete: Array<AssetRefusal>;
  /**
   * Files edited or deleted since an earlier decompile and left so, because the gamedata still gives what it gave
   * then.
   */
  edited: Array<string>;
  refused: Array<AssetRefusal>;
  /** Files that an earlier decompile wrote and the gamedata no longer gives, left in the tree. */
  orphans: Array<string>;
};

/** Quality of a compile. Only levels differ between the two. */
export enum EGamedataProfile {
  /** Levels are lit as their scenes ask, for the game people play. */
  RELEASE = "release",
  /** Levels are lit by a quick estimate, for checking a change. */
  DEV = "dev",
}

/** Every `EGamedataProfile` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type GamedataProfile = `${EGamedataProfile}`;

/** Counts of a rawdata tree's units by their state in a compiled gamedata, per rule and per level. */
export type GamedataSurvey = {
  /** Profile the gamedata was compiled with; `None` when nothing was compiled into it. */
  profile: GamedataProfile | null;
  /** Every unit, by rule. */
  kinds: Partial<{ [key in AssetRule]: GamedataSurveyRow }>;
  /** Units in each level's directory, including the level itself, by level name. */
  levels: { [key in string]: GamedataSurveyRow };
  /** Rawdata files that no compile takes, each with the reason. */
  refused: Array<AssetRefusal>;
  /** Gamedata files that no rawdata file gives. */
  orphans: Array<string>;
};

/** Counts of the units of one rule or level by their state since the last compile. */
export type GamedataSurveyRow = {
  /** Units up to date. */
  current: number;
  /** Units with a change since their last build. */
  stale: number;
  /** Units never built. */
  unbuilt: number;
  /** Change in the first stale unit found. */
  firstStale: AssetRefusal | null;
};

/**
 * Selection of units to build: those of the named rules and levels, or every unit when none is named.
 *
 * A game spawn also selects the levels it is built from. A unit left out stays as it is, and is reported when stale.
 */
export type GamedataTargets = {
  rules: Array<AssetRule>;
  /** Levels by directory name, each with every unit in its directory. */
  levels: Array<string>;
};

/** Timing of one level part in a compile, with the steps it ran. */
export type LevelPartTiming = {
  level: string;
  /** Name of the part, as in the record. */
  part: string;
  /** Start time, counted from the start of the compile. */
  start: number;
  /** Time it took, including any part built again for it. */
  duration: number;
  /** Steps it ran; empty for the build and for a part left up to date. */
  steps: Array<LevelStepTiming>;
};

/** Timing of one step of a level part, with the device that traced its rays and the spans of its work. */
export type LevelStepTiming = {
  step: LevelCompileStep;
  /** Time it took. */
  duration: number;
  /** Device that traced its rays; `None` when it traced none. */
  tracedOn: RayTraceDevice | null;
  /** Spans of its work, in the order they started. */
  phases: Array<JobSpan>;
};
