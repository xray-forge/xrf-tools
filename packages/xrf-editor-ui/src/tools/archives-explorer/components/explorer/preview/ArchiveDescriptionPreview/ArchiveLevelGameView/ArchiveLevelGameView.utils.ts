import { formatCount } from "@xrf/format";
import { ArchiveLevelGameSpawn } from "@xrf/ipc/types/xrf-editor-archives";
import { Nullable } from "@xrf/types";

/**
 * Describes the kind of a group of respawn points.
 *
 * @param spawn - Group to describe.
 * @returns Engine's name of the kind, capitalized, or the stored number for an unnamed one.
 */
export function describeSpawnKind(spawn: ArchiveLevelGameSpawn): string {
  if (!spawn.label) {
    return `Kind ${spawn.kind}`;
  }

  return spawn.label.charAt(0).toUpperCase() + spawn.label.slice(1);
}

/**
 * Describes the number of respawn points that name a spawn preset.
 *
 * @param spawn - Group to describe.
 * @returns Phrase for the count, or null when no point names one.
 */
export function describeSpawnProfiles(spawn: ArchiveLevelGameSpawn): Nullable<string> {
  return spawn.profiled ? `${formatCount(spawn.profiled)} of them name a spawn preset` : null;
}
