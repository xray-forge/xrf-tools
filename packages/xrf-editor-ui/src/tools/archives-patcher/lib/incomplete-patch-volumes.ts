import { ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

/**
 * Returns the volumes that a cancelled patch left in the output.
 *
 * @param result - Report of the run.
 * @returns Paths of the volumes, or an empty list for a finished run and for one that removed its own.
 */
export function listIncompletePatchVolumes(result: ArchivePatchResult): Array<string> {
  return result.outcome === EJobOutcome.CANCELLED && result.publication.kind === "published"
    ? result.publication.volumesOpened
    : [];
}
