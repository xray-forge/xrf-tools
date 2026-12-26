import { formatCount } from "@xrf/format";
import { ArchiveExtractDirectoryResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a directory extraction ended, for the notification centre.
 *
 * A cancelled run is informational: it leaves a valid but partial tree, as a cancelled unpack does.
 *
 * @param prefix - Engine path of the extracted directory; empty for the archive root.
 * @param destination - Directory the files were written to.
 * @param outcome - Outcome of the run.
 * @returns Notice to record.
 */
export function describeExtractOutcome(
  prefix: string,
  destination: string,
  outcome: IJobOutcome<ArchiveExtractDirectoryResult>
): IJobNotice {
  const { result, error } = outcome;
  const from: string = prefix || "the archive root";

  if (error) {
    return describeJobFailure(`Could not extract ${from}`, destination, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        `Stopped after ${formatCount(result.extractedCount)} file(s).`,
        "What was written was left in place:",
        destination,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: `Stopped extracting ${from}`,
    };
  }

  return {
    details: destination,
    severity: ENotificationSeverity.SUCCESS,
    // The files were written even when the response has no count.
    title: result ? `Extracted ${formatCount(result.extractedCount)} file(s) from ${from}` : `Extracted ${from}`,
  };
}
