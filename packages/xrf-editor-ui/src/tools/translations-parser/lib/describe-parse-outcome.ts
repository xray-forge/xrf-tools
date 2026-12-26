import { formatCount } from "@xrf/format";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { TranslationParseResult } from "@xrf/ipc/types/xrf-translation";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

import { listTranslationParseFindings } from "./parse-findings";

/**
 * Describes a finished translation import for the notification centre.
 *
 * A cancelled import leaves complete sources, and the rest untouched. A dry run says what it would have changed.
 *
 * @param output - Directory the JSON sources were written to.
 * @param outcome - Outcome of the run.
 * @returns Notice of the outcome.
 */
export function describeTranslationParseOutcome(
  output: string,
  outcome: IJobOutcome<TranslationParseResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not import translations", output, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        `Read ${formatCount(result.stats.filesRead)} table(s) before stopping.`,
        "What was written was left in place; running it again finishes the job.",
        output,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped importing translations",
    };
  }

  const findings: number = result ? listTranslationParseFindings(result).length : 0;
  // Findings outrank the mode, as in the result view: a dry run with findings is a warning too.
  const findingsSuffix: string = findings ? `, ${formatCount(findings)} finding(s)` : "";

  if (result?.isDryRun) {
    return {
      details: output,
      severity: findings ? ENotificationSeverity.WARNING : ENotificationSeverity.INFO,
      title: `Import would change ${formatCount(result.stats.filesCreated + result.stats.filesUpdated)} file(s)${findingsSuffix}`,
    };
  }

  return {
    details: output,
    severity: findings ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: `Imported ${formatCount(result?.stats.filesRead ?? 0)} table(s)${findingsSuffix}`,
  };
}
