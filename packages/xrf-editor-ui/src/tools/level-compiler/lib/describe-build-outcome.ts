import { formatCount } from "@xrf/format";
import { LevelBuildResult } from "@xrf/ipc/types/xrf-editor-levels";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { LevelBuildRequest } from "@xrf/ipc/types/xrf-level-rawdata";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import {
  describeRayTraceUse,
  hasRayTraceFallback,
  IRayTraceUse,
  listReportRayTraceUses,
} from "@/core/level/lib/compiler/ray-trace-use";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * What the notification centre says when a build ends.
 *
 * Pure: the jobs service calls it when the run settles, possibly after this tool closed. A build that refused a part
 * is a warning, since the level lacks that breakable or ladder, and so is a compile whose rays the CPU traced in a
 * GPU's place.
 */
export function describeBuildOutcome(request: LevelBuildRequest, outcome: IJobOutcome<LevelBuildResult>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not build the level", request.source, error);
  }

  if (!result?.report) {
    return {
      details: ["Stopped before writing; nothing was written.", request.destination].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped building the level",
    };
  }

  if (result.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        "The build was written; the compile was stopped, and what it wrote so far stays.",
        request.destination,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped compiling the level",
    };
  }

  const findings: number = result.report.findings.length;
  const compiled: number = result.compile?.steps.length ?? 0;
  const uses: Array<IRayTraceUse> = listReportRayTraceUses(result.compile);

  return {
    details: [
      request.source,
      request.destination,
      `${formatCount(result.report.files.length)} files written.`,
      ...(compiled > 0 ? [`${formatCount(compiled)} compile steps run.`] : []),
      ...uses.map(describeRayTraceUse),
      ...(findings > 0 ? [`${formatCount(findings)} parts were refused.`] : []),
    ].join("\n"),
    severity: findings > 0 || hasRayTraceFallback(uses) ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: compiled > 0 ? "Built and compiled the level" : "Built the level",
  };
}
