import { CheckReport, Finding } from "@xrf/ipc/types/xrf-report";
import { GameSpawnOutcome } from "@xrf/ipc/types/xrf-spawn-builder";

/**
 * @param spawn - What a build wrote.
 * @returns Every finding its report holds, check by check, each naming its level.
 */
export function listSpawnFindings(spawn: GameSpawnOutcome): Array<Finding> {
  return spawn.report.checks.flatMap((check: CheckReport) => check.findings);
}

/**
 * @param spawn - What a build wrote.
 * @returns How many findings its report holds.
 */
export function countSpawnFindings(spawn: GameSpawnOutcome): number {
  return listSpawnFindings(spawn).length;
}
