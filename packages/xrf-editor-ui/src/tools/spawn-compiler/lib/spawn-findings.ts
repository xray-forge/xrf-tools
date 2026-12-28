import { GameSpawnOutcome } from "@xrf/ipc/types/xray-spawn-builder";
import { CheckReport, Finding } from "@xrf/ipc/types/xrf-report";

/**
 * Lists every finding of a build's report, check by check.
 *
 * @param spawn - Outcome of the build.
 * @returns The findings, each naming its level.
 */
export function listSpawnFindings(spawn: GameSpawnOutcome): Array<Finding> {
  return spawn.report.checks.flatMap((check: CheckReport) => check.findings);
}

/**
 * Counts the findings of a build's report.
 *
 * @param spawn - Outcome of the build.
 * @returns Number of findings over all checks.
 */
export function countSpawnFindings(spawn: GameSpawnOutcome): number {
  return listSpawnFindings(spawn).length;
}
