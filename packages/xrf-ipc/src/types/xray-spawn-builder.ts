// Auto-generated rust bindings. Do not edit it manually.

import { Report } from "#/types/xrf-report";

/** Options of a game spawn build. */
export type GameSpawnOptions = {
  /** Level the actor starts on, xrAI's `-start`; `None` keeps the actor's own level. */
  start: string | null;
  /**
   * Whether a restrictor that cuts an AI map apart is an error rather than a warning, as in xrAI without
   * `-no_separator_check`.
   */
  isSeparatorStrict: boolean;
};

/** Result of a game spawn build from a gamedata root. */
export type GameSpawnOutcome = {
  /** Path of the written spawn file. */
  path: string;
  /** Names of the levels built, in id order. */
  levels: Array<string>;
  guid: string;
  graphGuid: string;
  objects: number;
  artefactPoints: number;
  patrols: number;
  report: Report;
};

/** Request to build a game spawn from a gamedata root. */
export type GameSpawnRequest = {
  /** Root directory that holds `configs/game_levels.ltx`. */
  gamedata: string;
  /** Directory of the levels' directories; `None` for `levels/` under `gamedata`. */
  levelsRoot: string | null;
  /**
   * Levels to build, by directory name; `None` for every listed level whose directory holds `level.ai`, `level.spawn`
   * and `level.game`.
   */
  levels: Array<string> | null;
  /** Directory the spawn is written into; `None` for `spawns/` under `gamedata`. */
  destination: string | null;
  /** Name of the spawn, written as `<name>.spawn`. */
  name: string;
  options: GameSpawnOptions;
  /**
   * Whether to replace an existing spawn of the same name, ignoring case. Otherwise the build fails before reading a
   * level.
   */
  isForced: boolean;
};

/** A level of the game's level list. */
export type SpawnListedLevel = {
  /** Directory name, as used in a request. */
  name: string;
  /** Name used for the level in a graph point's connection. */
  caption: string;
  id: number;
  /** Whether the level's directory holds `level.ai`, `level.spawn` and `level.game`. */
  isComplete: boolean;
};
