import { CaptureOutcome } from "@xrf/ipc/types/xrf-editor-render";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes a finished level map capture for the notification centre.
 *
 * @param path - PNG file of the map.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeLevelCaptureOutcome(path: string, outcome: IJobOutcome<CaptureOutcome>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not capture the level map", path, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: "Nothing was written: the level map is written only once every tile is back.",
      severity: ENotificationSeverity.INFO,
      title: "Capturing the level map was stopped",
    };
  }

  return {
    details: path,
    severity: ENotificationSeverity.SUCCESS,
    title: `Captured a ${result?.width ?? 0} × ${result?.height ?? 0} level map`,
  };
}
