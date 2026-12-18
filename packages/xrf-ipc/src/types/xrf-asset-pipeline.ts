// Auto-generated rust bindings. Do not edit it manually.

import { JobSpan } from "#/types/xrf-job";
import { LevelCompileStep, RayTraceDevice } from "#/types/xrf-level-compiler";

/** One file a run, or the rule with a form for it, did not take, with why. */
export type AssetRefusal = {
  path: string;
  reason: string;
};

/** How a file of gamedata, or a level's directory of them, and its rawdata become each other. */
export enum EAssetRule {
  /**
   * The same file on both sides: every kind no other rule has a source form for, and a file its form does not support
   * or would not give back.
   */
  KEPT = "kept",
  /** A game's spawn, as the levels it is built from. */
  GAME_SPAWN = "gameSpawn",
  /** A level's directory, as the scene it is built from. */
  LEVEL = "level",
  /** A model, as the object it is exported from. */
  MODEL = "model",
  /** The particle library, as a directory of its effects and groups. */
  PARTICLES = "particles",
  /** A game's or a level's spawn, as a directory of its objects. */
  SPAWN = "spawn",
}

/** Every `EAssetRule` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type AssetRule = `${EAssetRule}`;

/** How long a compile took over the units of one rule. */
export type AssetRuleTiming = {
  /** How many units settled. */
  units: number;
  /** Their times summed: work, which runs on many threads at once, not the wall time it took. */
  duration: number;
  /** The unit that took longest, none where no unit settled. */
  slowest: string | null;
  /** How long it took. */
  slowestDuration: number;
};

/** How many files one rule made of a run's inputs. */
export type AssetTally = {
  written: number;
  /** The files that already held what the rule gives. */
  unchanged: number;
  /** The files of units an earlier compile left up to date, which were not built again. */
  current: number;
};

/** What a compile of a whole gamedata came to. */
export type GamedataCompileResult = {
  /** How many files of gamedata each rule gave. */
  rules: Partial<{ [key in AssetRule]: AssetTally }>;
  /** The files of the rawdata that were not compiled, and the files of the gamedata their directory did not give. */
  refused: Array<AssetRefusal>;
  /** What of a converted file's sources the file was compiled without, each by the file it would be in. */
  incomplete: Array<AssetRefusal>;
  /** The files of the gamedata no file of the rawdata gives, left where they are. */
  orphans: Array<string>;
  /** The files of the gamedata no file of the rawdata gives, deleted by a compile asked to clean. */
  removed: Array<string>;
  /**
   * The units the compile was not asked to build though what they were built from or gave changed, each with what.
   * The next compile of everything builds them.
   */
  stale: Array<AssetRefusal>;
  /** The game spawns written over another, with which no game saved on the one before loads. */
  replacedSpawns: Array<string>;
  /** Where the compile's time went. */
  timings: GamedataCompileTimings;
};

/** Where a compile's time went: the units of each rule, and each part of each level. */
export type GamedataCompileTimings = {
  /** The units of each rule but the levels', which settle as their parts. */
  rules: Partial<{ [key in AssetRule]: AssetRuleTiming }>;
  /** Each part of each level settled, in the order they started. */
  levelParts: Array<LevelPartTiming>;
};

/** What a decompile of a whole gamedata came to. */
export type GamedataDecompileResult = {
  /** How many files of rawdata each rule gave. */
  rules: Partial<{ [key in AssetRule]: AssetTally }>;
  /** How many files of the gamedata were left out on purpose. */
  excluded: number;
  /** The files of the gamedata kept as they are though a rule has a form for them, as it would not give them back. */
  unconverted: Array<AssetRefusal>;
  /** What the sources of a converted file would not give back of it, each by the file it is of. */
  incomplete: Array<AssetRefusal>;
  /**
   * The files edited or deleted since an earlier decompile wrote them and left so, the gamedata still giving what it
   * gave then.
   */
  edited: Array<string>;
  refused: Array<AssetRefusal>;
  /** The files an earlier decompile wrote that the gamedata no longer gives, left in the tree. */
  orphans: Array<string>;
};

/** How finely a gamedata is compiled. Only levels tell the two apart. */
export enum EGamedataProfile {
  /** A level lit as its scene asks, for the game people play. */
  RELEASE = "release",
  /** A level lit by a quick estimate, for looking at a change. */
  DEV = "dev",
}

/** Every `EGamedataProfile` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type GamedataProfile = `${EGamedataProfile}`;

/**
 * How a rawdata tree stands against a gamedata compiled from it, by kind and by level, with nothing built or written:
 * what a compile would build, and what it may be asked to.
 */
export type GamedataSurvey = {
  /** The profile the gamedata was compiled with; none where nothing was compiled into it. */
  profile: GamedataProfile | null;
  /** Every unit, by its rule. */
  kinds: Partial<{ [key in AssetRule]: GamedataSurveyRow }>;
  /** The units of each level's directory, the level's own among them, by the level's name. */
  levels: { [key in string]: GamedataSurveyRow };
  /** The files of the rawdata no compile takes, with why. */
  refused: Array<AssetRefusal>;
  /** The files of the gamedata no file of the rawdata gives. */
  orphans: Array<string>;
};

/** How the units of one kind, or of one level, stand against the last compile into a gamedata. */
export type GamedataSurveyRow = {
  /** The units up to date. */
  current: number;
  /** The units the last compile built that something changed since. */
  stale: number;
  /** The units no compile built. */
  unbuilt: number;
  /** What changed for the first stale unit the survey met. */
  firstStale: AssetRefusal | null;
};

/**
 * What a compile builds: every unit where nothing is named, else the units of the rules and the levels named, with
 * what they are built from where it is stale. A unit it leaves out stays as the last compile built it, or is named
 * stale.
 */
export type GamedataTargets = {
  rules: Array<AssetRule>;
  /** The levels by the names of their directories, each with every unit in its directory. */
  levels: Array<string>;
};

/** When one part of a level settled in a compile and how long it took, with the steps it ran. */
export type LevelPartTiming = {
  level: string;
  /** The part's name, as a record's unit carries it. */
  part: string;
  /** When it started, from the compile's start. */
  start: number;
  /** How long it took, a part built again for it included. */
  duration: number;
  /** The steps it ran, none where it was left up to date or is the build. */
  steps: Array<LevelStepTiming>;
};

/**
 * How long one step of a level's part ran, where its rays were traced, and the spans of its work: its report without
 * what the step made.
 */
export type LevelStepTiming = {
  step: LevelCompileStep;
  /** How long it ran. */
  duration: number;
  /** What traced its rays, none where it traced none. */
  tracedOn: RayTraceDevice | null;
  /** The spans of its work, in the order they started. */
  phases: Array<JobSpan>;
};
