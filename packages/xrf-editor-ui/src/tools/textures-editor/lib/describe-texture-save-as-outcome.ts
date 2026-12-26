import { TextureSaveAsOutcome } from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a Save as ended, for the notification centre.
 *
 * @param reference - Engine reference of the original.
 * @param destination - Texture name requested for the copy.
 * @param outcome - Outcome of the job.
 * @returns Notice with the copy and the written files.
 */
export function describeTextureSaveAsOutcome(
  reference: string,
  destination: string,
  outcome: IJobOutcome<TextureSaveAsOutcome>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not save texture as", `${reference} as ${destination}`, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [destination, "Nothing was written: the copy's files are written together or not at all."].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Save as was stopped",
    };
  }

  return {
    details: [result?.reference ?? destination, ...(result?.written ?? [])].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: `Saved ${reference} as ${result?.reference ?? destination}`,
  };
}
