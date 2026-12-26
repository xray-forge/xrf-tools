import { ELevelSpawnRelease, LevelSpawnRelease } from "@xrf/ipc/types/xrf-level-source";

/**
 * Reasons why a new game releases an object: the config and section that name it, and the result.
 */
const RELEASE_REASONS: Readonly<Record<LevelSpawnRelease, string>> = {
  [ELevelSpawnRelease.REMOVE_OBJECTS]: "Removed by new_game_setup.ltx [remove_objects]",
  [ELevelSpawnRelease.REPLACE_ITEMS]:
    "Replaced by dynamic_item_spawn.ltx [replace_items]; the replacement is not placed",
};

/**
 * Describes why a new game releases an object.
 */
export function describeLevelSpawnRelease(release: LevelSpawnRelease): string {
  return RELEASE_REASONS[release];
}
