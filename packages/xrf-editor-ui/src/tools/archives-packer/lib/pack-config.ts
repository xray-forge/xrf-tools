import {
  ArchivePackConfig,
  ArchivePackDirectory,
  EArchivePackMode,
  EArchiveVolumeExtension,
} from "@xrf/ipc/types/xrf-archive-pack";

import { DEFAULT_ENTRY_POINT, HEADER_AUTO_LOAD, HEADER_ENTRY_POINT } from "@/core/archive/lib/header";

/**
 * What the editor opens on before the packer answers with its own defaults.
 */
export const FALLBACK_PACK_CONFIG: ArchivePackConfig = {
  source: "",
  destination: "",
  name: "gamedata",
  includeFiles: [],
  includeDirectories: [],
  excludeDirectories: [],
  excludeExtensions: [],
  isWithSkipList: true,
  header: [
    { key: HEADER_AUTO_LOAD, value: "true" },
    { key: HEADER_ENTRY_POINT, value: DEFAULT_ENTRY_POINT },
  ],
  mode: EArchivePackMode.COMPRESS,
  // As the packer's own defaults: the format decides, which for a .db set is what the engine opens.
  maxVolumeSize: null,
  volumeExtension: EArchiveVolumeExtension.DB,
};

/**
 * Replaces one directory rule in place.
 *
 * @param directories - Rules the configuration holds.
 * @param index - Position of the rule to change.
 * @param patch - Fields to write over that rule.
 * @returns A new list with the rule at `index` updated.
 */
export function withDirectoryAt(
  directories: Array<ArchivePackDirectory>,
  index: number,
  patch: Partial<ArchivePackDirectory>
): Array<ArchivePackDirectory> {
  return directories.map((directory, at) => (at === index ? { ...directory, ...patch } : directory));
}

/**
 * Checks whether selection covers the source root; exclusion rules still apply.
 *
 * @param config - Pack configuration.
 * @returns Whether both include lists are empty.
 */
export function isWholeDirectory(config: ArchivePackConfig): boolean {
  return !config.includeDirectories.length && !config.includeFiles.length;
}
