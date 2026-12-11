import { formatCount } from "@xrf/format";
import { LevelDecompileResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LevelDecompileRequest } from "@xrf/ipc/types/xrf-level-rawdata";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * What the notification centre says when a decompile ends.
 *
 * Pure: the jobs service calls it when the run settles, possibly after this tool closed. A decompile that left
 * something out is a warning success, since the scene lacks what the level held.
 */
export function describeDecompileOutcome(
  request: LevelDecompileRequest,
  outcome: IJobOutcome<LevelDecompileResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not decompile the level", request.source, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED || !result?.report) {
    return {
      details: ["Stopped before writing; nothing was written.", request.source].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped decompiling the level",
    };
  }

  const findings: number = result.report.findings.length;

  return {
    details: [
      request.source,
      request.destination,
      ...(findings > 0 ? [`${formatCount(findings)} pieces the scene cannot hold were left out.`] : []),
    ].join("\n"),
    severity: findings > 0 ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: "Decompiled the level",
  };
}
