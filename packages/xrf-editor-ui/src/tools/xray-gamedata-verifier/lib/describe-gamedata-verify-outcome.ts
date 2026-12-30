import { GamedataCheckSummary, GamedataVerifySummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { EStatus } from "@xrf/ipc/types/xrf-report";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Returns the checks that did not pass and were not skipped.
 */
export function selectFailedChecks(summary: GamedataVerifySummary): Array<GamedataCheckSummary> {
  return summary.checks.filter(
    (check: GamedataCheckSummary) => check.status !== EStatus.PASSED && check.status !== EStatus.SKIPPED
  );
}

/**
 * Describes a finished gamedata verification for the notification centre.
 *
 * A stopped run is reported as information, since checks that never started must not count as passed. `incomplete` is
 * separate from `failed`: such a check could not read everything it needed, so it found no problem.
 *
 * @param root - Verified gamedata root.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeGamedataVerifyOutcome(root: string, outcome: IJobOutcome<GamedataVerifySummary>): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not verify gamedata", root, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED) {
    return {
      details: [
        `Reported ${result.checks.length} check(s) before stopping.`,
        "Interrupted checks are incomplete; remaining checks were not run.",
        root,
      ].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped verifying gamedata",
    };
  }

  if (!result) {
    return { details: root, severity: ENotificationSeverity.INFO, title: "Verified gamedata" };
  }

  const failed: Array<GamedataCheckSummary> = selectFailedChecks(result);

  if (!failed.length) {
    return {
      details: root,
      severity: ENotificationSeverity.SUCCESS,
      title: `Gamedata passed ${result.checks.length} check(s)`,
    };
  }

  return {
    details: [root, ...failed.map((check: GamedataCheckSummary) => `${check.check}: ${check.summary}`)].join("\n"),
    severity: result.status === EStatus.INCOMPLETE ? ENotificationSeverity.WARNING : ENotificationSeverity.ERROR,
    title: `Gamedata ${result.status}: ${failed.length} of ${result.checks.length} check(s)`,
  };
}
