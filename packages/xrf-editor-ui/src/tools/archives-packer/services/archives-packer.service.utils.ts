import { ArchivePackConfig } from "@xrf/ipc/types/xrf-archive-pack";

/**
 * What a configuration file actually carries, as one comparable value.
 */
export function toSavedState(config: ArchivePackConfig): string {
  return JSON.stringify([
    config.includeDirectories,
    config.includeFiles,
    config.excludeDirectories,
    config.excludeExtensions,
    config.header,
  ]);
}
