import { formatCount } from "@xrf/format";
import { ArchivePatchConfig, ArchivePatchResult } from "@xrf/ipc/types/xrf-archive-pack";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeIncompleteVolumes } from "@/core/archive/lib/incomplete-volumes";
import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { listIncompletePatchVolumes } from "@/tools/archives-patcher/lib/incomplete-patch-volumes";

/**
 * Describes how a comparison or a patch ended, for the notification centre.
 *
 * It must not read the tool's state, because a job can finish after the tool is closed.
 *
 * @param config - Configuration of the run.
 * @param outcome - Outcome of the run.
 * @returns Notice to record.
 */
export function describePatchOutcome(config: ArchivePatchConfig, outcome: IJobOutcome<ArchivePatchResult>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not build patch", config.target ?? config.input, error);
  }

  if (!result) {
    return { severity: ENotificationSeverity.ERROR, title: "Could not build patch" };
  }

  const carried: number = result.added.length + result.modified.length;

  if (result.outcome === EJobOutcome.CANCELLED) {
    const incomplete: Array<string> = listIncompletePatchVolumes(result);

    return {
      details: incomplete.length
        ? describeIncompleteVolumes(incomplete)
        : "Nothing was published; the destination was left as it was found.",
      severity: incomplete.length ? ENotificationSeverity.WARNING : ENotificationSeverity.INFO,
      title: "Stopped building patch",
    };
  }

  switch (result.publication.kind) {
    case "published":
      return {
        details: [
          `${formatCount(carried)} entry(s) carried into ${result.publication.volumes.length} volume(s).`,
          ...result.publication.volumes,
        ].join("\n"),
        severity: ENotificationSeverity.SUCCESS,
        title: "Published patch",
      };

    case "unnecessary":
      return {
        details: "The two worlds hold the same files, so no patch was written.",
        severity: ENotificationSeverity.INFO,
        title: "Nothing to patch",
      };

    default:
      return {
        details: `${formatCount(carried)} entry(s) would be carried.`,
        severity: ENotificationSeverity.INFO,
        title: "Compared archives",
      };
  }
}
