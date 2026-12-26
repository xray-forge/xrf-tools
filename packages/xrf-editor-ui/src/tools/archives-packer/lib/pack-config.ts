import {
  ArchivePackConfig,
  ArchivePackDirectory,
  EArchivePackMode,
  EArchiveVolumeExtension,
} from "@xrf/ipc/types/xrf-archive-pack";

import { DEFAULT_ENTRY_POINT, HEADER_AUTO_LOAD, HEADER_ENTRY_POINT } from "@/core/archive/lib/header";

/**
 * Configuration the editor opens when the packer's own defaults cannot be read.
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
  // With null the format decides, which for a `.db` set is the largest volume the engine opens.
  maxVolumeSize: null,
  volumeExtension: EArchiveVolumeExtension.DB,
};

/**
 * Returns the directory rules with one of them changed.
 *
 * @param directories - Rules of the configuration.
 * @param index - Position of the rule to change.
 * @param patch - Fields to override in that rule.
 * @returns New list of rules.
 */
export function withDirectoryAt(
  directories: Array<ArchivePackDirectory>,
  index: number,
  patch: Partial<ArchivePackDirectory>
): Array<ArchivePackDirectory> {
  return directories.map((directory, at) => (at === index ? { ...directory, ...patch } : directory));
}

/**
 * Returns whether a configuration selects the whole source directory. Exclusion rules still apply.
 *
 * @param config - Pack configuration.
 * @returns Whether both include lists are empty.
 */
export function isWholeDirectory(config: ArchivePackConfig): boolean {
  return !config.includeDirectories.length && !config.includeFiles.length;
}
