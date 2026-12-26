import { formatCount } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { TranslationVerifyResult } from "@xrf/ipc/types/xrf-translation";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes a finished translation check for the notification centre.
 *
 * A cancelled check is reported as information, since it read only part of the tree. A problem in the game outranks a
 * missing translation, which the game shows as its id.
 *
 * @param sources - Source tree of the run.
 * @param outcome - Outcome of the run.
 * @returns Notice of the outcome.
 */
export function describeTranslationVerifyOutcome(
  sources: string,
  outcome: IJobOutcome<TranslationVerifyResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not check translations", sources, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [`Checked ${formatCount(result.checkedTranslationsCount)} id(s) before stopping.`, sources].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped checking translations",
    };
  }

  const findings: number = result?.engineFindings.length ?? 0;

  if (findings) {
    return {
      details: sources,
      severity: ENotificationSeverity.ERROR,
      title: `Translations the game would refuse or show wrong: ${findings} problem(s)`,
    };
  }

  const missing: number = result?.missingTranslationsCount ?? 0;

  return {
    details: sources,
    severity: missing ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: missing ? `Translations are incomplete: ${missing} missing` : "Translations are complete",
  };
}
