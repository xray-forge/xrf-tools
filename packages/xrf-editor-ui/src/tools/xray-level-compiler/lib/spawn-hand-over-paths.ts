import { getPathDirectory, getPathSeparator } from "@xrf/path";
import { Nullable } from "@xrf/types";

/**
 * Spawn compiler paths for a level that a build wrote.
 */
export interface ISpawnHandOverPaths {
  /** Directory that holds the level's directory, whose other levels are built too. */
  levelsRoot: string;
  /** `spawns` directory beside the levels root, as in a gamedata. */
  destination: string;
  /** Game data of the compile, whose `configs\game_levels.ltx` lists the level, or null without one. */
  gamedata: Nullable<string>;
}

/**
 * Returns the spawn compiler's form paths for a built level directory.
 */
export function getSpawnHandOverPaths(level: string, gamedata: Nullable<string>): ISpawnHandOverPaths {
  const separator: string = getPathSeparator(level);
  const levelsRoot: string = getPathDirectory(level.replace(/[\\/]+$/, ""));

  return {
    levelsRoot,
    destination: [getPathDirectory(levelsRoot), "spawns"].join(separator),
    gamedata,
  };
}
