import { TextureSaveOutcome } from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a texture save ended, for the notification centre.
 *
 * @param reference - Engine reference of the texture.
 * @param outcome - Outcome of the job.
 * @returns Notice with the texture and the written files.
 */
export function describeTextureSaveOutcome(reference: string, outcome: IJobOutcome<TextureSaveOutcome>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not save texture", reference, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [reference, "Nothing was written: both files are prepared before either is published."].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Saving the texture was stopped",
    };
  }

  return {
    details: [reference, ...(result?.written ?? [])].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: `Saved ${result?.written.length ?? 0} texture file(s)`,
  };
}
