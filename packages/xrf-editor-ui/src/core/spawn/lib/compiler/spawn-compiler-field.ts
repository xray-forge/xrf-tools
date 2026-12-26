/**
 * Storage ids of the spawn compiler's path fields.
 *
 * A tool that passes built levels to the compiler writes the same ids its form reads.
 */
export enum ESpawnCompilerField {
  /** Game data with `configs/game_levels.ltx`. */
  GAMEDATA = "gamedata",
  /** Directory that holds a directory per built level. */
  LEVELS_ROOT = "levels-root",
  /** Directory the spawn is written into. */
  DESTINATION = "destination",
}
