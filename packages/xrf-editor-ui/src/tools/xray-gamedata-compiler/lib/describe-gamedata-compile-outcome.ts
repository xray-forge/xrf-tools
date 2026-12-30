import { formatCount } from "@xrf/format";
import { AssetTally, GamedataCompileResult, LevelPartTiming } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataCompileRequest, GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import {
  describeRayTraceUse,
  hasRayTraceFallback,
  IRayTraceUse,
  listRayTraceUses,
} from "@/core/level/lib/compiler/ray-trace-use";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Counts the files of a compile that need attention, as the command line does.
 *
 * @param result - Result of the compile.
 * @returns Number of files to look at before the gamedata is the whole build of the rawdata.
 */
export function countCompileFindings(result: GamedataCompileResult): number {
  return result.refused.length + result.incomplete.length + result.orphans.length + result.stale.length;
}

/**
 * Lists the devices that traced the rays of the compiled levels.
 */
export function listCompileRayTraceUses(result: GamedataCompileResult): Array<IRayTraceUse> {
  return listRayTraceUses(result.timings.levelParts.flatMap((part: LevelPartTiming) => part.steps));
}

/**
 * Describes a finished gamedata compile for the notification centre.
 *
 * A successful compile is a warning when files need attention or the CPU traced rays instead of a GPU. It is also one
 * when a game spawn was replaced, since games saved with the old spawn no longer load.
 *
 * @param request - Request of the compile.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeGamedataCompileOutcome(
  request: GamedataCompileRequest,
  outcome: IJobOutcome<GamedataCompileSummary>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not compile the gamedata", request.rawdata, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED || !result?.result) {
    return {
      details: ["Stopped before writing; the gamedata is as it was.", request.rawdata].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped compiling the gamedata",
    };
  }

  const compiled: GamedataCompileResult = result.result;
  const totals: AssetTally = sumAssetTallies(compiled.rules);
  const findings: number = countCompileFindings(compiled);
  const uses: Array<IRayTraceUse> = listCompileRayTraceUses(compiled);

  return {
    details: [
      request.rawdata,
      request.gamedata,
      `${formatCount(totals.written)} file(s) written, ${formatCount(totals.unchanged)} unchanged, ` +
        `${formatCount(totals.current)} up to date.`,
      ...(findings > 0 ? [`${formatCount(findings)} file(s) to look at.`] : []),
      ...uses.map(describeRayTraceUse),
      ...compiled.replacedSpawns.map(
        (spawn: string) => `${spawn} was compiled anew: a game saved with the one before it does not load with it.`
      ),
    ].join("\n"),
    severity:
      findings > 0 || compiled.replacedSpawns.length > 0 || hasRayTraceFallback(uses)
        ? ENotificationSeverity.WARNING
        : ENotificationSeverity.SUCCESS,
    title: "Compiled the gamedata",
  };
}
