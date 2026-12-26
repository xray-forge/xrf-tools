import { TextureEncodingComparison } from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a format comparison ended, for the notification centre.
 *
 * @param reference - Engine reference of the texture.
 * @param outcome - Outcome of the job.
 * @returns Notice with the texture and the compared formats.
 */
export function describeTextureCompareOutcome(
  reference: string,
  outcome: IJobOutcome<TextureEncodingComparison>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not compare texture formats", reference, error);
  }

  const count: number = result?.candidates.length ?? 0;

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [reference, `Weighed ${count} format(s) before stopping; those are still available to save.`].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Comparing the texture formats was stopped",
    };
  }

  return {
    details: [reference, ...(result?.candidates ?? []).map((candidate) => candidate.label)].join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: `Weighed ${count} texture format(s)`,
  };
}
