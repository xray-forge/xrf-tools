import { formatCount } from "@xrf/format";
import { LevelDecompileRequest } from "@xrf/ipc/types/xray-level-rawdata";
import { LevelDecompileResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes a finished decompile for the notification centre.
 *
 * A successful decompile is a warning when it left something of the level out of the scene. The tool may already be
 * closed, so it reads no state.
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
