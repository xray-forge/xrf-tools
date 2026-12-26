import { ArchivePackConfig, ArchivePackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a pack ended, for the notification centre.
 *
 * @param config - Configuration of the run.
 * @param outcome - Outcome of the run.
 * @returns Notice to record.
 */
export function describePackOutcome(config: ArchivePackConfig, outcome: IJobOutcome<ArchivePackResult>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not pack archives", config.source, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    // A stopped run removes its own volumes, unless it was allowed to replace an existing set. Its volumes then stay,
    // because the same paths may have held a working archive, and the notice lists them.
    return {
      details: result.volumesOpened.length
        ? [
            `Stopped after ${result.volumesOpened.length} volume(s). These files are incomplete and were not removed:`,
            ...result.volumesOpened,
          ].join("\n")
        : [config.destination, "Nothing was published: the output directory is as it was."].join("\n"),
      severity: ENotificationSeverity.WARNING,
      title: "Stopped packing archives",
    };
  }

  return {
    details: [config.source, config.destination].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: "Packed archives",
  };
}
