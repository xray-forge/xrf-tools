import { formatCount } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { TranslationBuildResult } from "@xrf/ipc/types/xrf-translation";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Describes a finished translation build for the notification centre.
 *
 * A cancelled build is reported as information: the tables it wrote are complete, and another build adds the rest.
 *
 * @param output - Directory the string tables were written to.
 * @param outcome - Outcome of the run.
 * @returns Notice of the outcome.
 */
export function describeTranslationBuildOutcome(
  output: string,
  outcome: IJobOutcome<TranslationBuildResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not build translations", output, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        `Wrote ${formatCount(result.files)} string table(s) from ${formatCount(result.sources)} source(s).`,
        "The rest were not compiled; running it again finishes the job.",
        output,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped building translations",
    };
  }

  return {
    details: output,
    severity: ENotificationSeverity.SUCCESS,
    title: `Built ${formatCount(result?.files ?? 0)} string table(s) from ${formatCount(result?.sources ?? 0)} source(s)`,
  };
}
