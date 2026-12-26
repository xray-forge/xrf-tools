import { formatCount } from "@xrf/format";
import { ArchiveUnpackResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how an unpack ended, for the notification centre.
 *
 * It must not read the tool's state, because a job can finish after the tool is closed. A cancelled run is
 * informational: it leaves a valid but partial tree.
 *
 * @param source - Directory the archives were read from.
 * @param destination - Directory the files were written to.
 * @param outcome - Outcome of the run.
 * @returns Notice to record.
 */
export function describeUnpackOutcome(
  source: string,
  destination: string,
  outcome: IJobOutcome<ArchiveUnpackResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not unpack archives", source, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        `Stopped after ${formatCount(result.filesUnpacked)} of ${formatCount(result.filesTotal)} entries.`,
        "What was written was left in place:",
        destination,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped unpacking archives",
    };
  }

  return {
    details: [source, destination].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: "Unpacked archives",
  };
}
