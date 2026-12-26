/**
 * Describes the volumes that a cancelled run left behind, for a notice.
 *
 * Only a run allowed to replace a set leaves any, because the same paths may have held a working archive.
 *
 * @param volumes - Paths of the volumes.
 * @returns Lines naming every volume.
 */
export function describeIncompleteVolumes(volumes: ReadonlyArray<string>): string {
  return [
    `Stopped after ${volumes.length} volume(s). These files are incomplete and were not removed:`,
    ...volumes,
  ].join("\n");
}
