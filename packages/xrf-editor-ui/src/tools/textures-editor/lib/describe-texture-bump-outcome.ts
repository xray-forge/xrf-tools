import { TextureMakeBumpOutcome } from "@xrf/ipc/types/xrf-editor-textures";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes how a bump generation ended, for the notification centre.
 *
 * Gloss too dark to show a specular response is a warning, as in the SDK, since the pair is written anyway.
 *
 * @param reference - Engine reference of the texture.
 * @param outcome - Outcome of the job.
 * @param minimumGlossPower - Threshold the gloss was compared with, or null until the vocabulary is read.
 * @returns Notice with the texture and the written files.
 */
export function describeTextureBumpOutcome(
  reference: string,
  outcome: IJobOutcome<TextureMakeBumpOutcome>,
  minimumGlossPower: Nullable<number>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not generate the bump pair", reference, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [reference, "Neither half was written: both are encoded before either is published."].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Generating the bump pair was stopped",
    };
  }

  if (result?.isGlossTooDark) {
    return {
      details: [
        reference,
        `Gloss power is ${(result.glossPower ?? 0).toFixed(3)}` +
          (minimumGlossPower === null ? ", too dark." : `, below ${minimumGlossPower}.`),
        "The pair was written; the surface will show almost no specular response.",
        result.bump,
        result.companion,
      ].join("\n"),
      severity: ENotificationSeverity.WARNING,
      title: "Generated a bump pair with almost no gloss",
    };
  }

  return {
    details: [reference, result?.bump ?? "", result?.companion ?? ""].filter(Boolean).join("\n"),
    severity: ENotificationSeverity.SUCCESS,
    title: "Generated the bump pair",
  };
}
