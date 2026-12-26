import { LevelSource } from "@xrf/ipc/types/xrf-level-source";

/**
 * Returns the directory path on disk of a level source, or the engine path of an asset.
 */
export function describeLevelSource(source: LevelSource): string {
  return source.kind === "directory" ? source.path : source.logicalPath;
}
