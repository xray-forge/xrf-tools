import { formatCount } from "@xrf/format";
import { AssetTally, GamedataCompileResult } from "@xrf/ipc/types/xrf-asset-pipeline";
import { GamedataCompileRequest, GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-gamedata";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * @param result - What a compile came to.
 * @returns How many files somebody has to look at before the gamedata is the rawdata's whole build, as the command line
 *   counts them.
 */
export function countCompileFindings(result: GamedataCompileResult): number {
  return result.refused.length + result.incomplete.length + result.orphans.length + result.stale.length;
}

/**
 * What the notification centre says when a gamedata compile ends.
 *
 * A compile that leaves files for somebody to look at is a warning success, and so is one that replaced a game spawn,
 * since a game saved with the old one does not load with the new one.
 *
 * @param request - What the compile was asked to do.
 * @param outcome - How it ended.
 * @returns What to record about it.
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

  return {
    details: [
      request.rawdata,
      request.gamedata,
      `${formatCount(totals.written)} file(s) written, ${formatCount(totals.unchanged)} unchanged, ` +
        `${formatCount(totals.current)} up to date.`,
      ...(findings > 0 ? [`${formatCount(findings)} file(s) to look at.`] : []),
      ...compiled.replacedSpawns.map(
        (spawn: string) => `${spawn} was compiled anew: a game saved with the one before it does not load with it.`
      ),
    ].join("\n"),
    severity:
      findings > 0 || compiled.replacedSpawns.length > 0
        ? ENotificationSeverity.WARNING
        : ENotificationSeverity.SUCCESS,
    title: "Compiled the gamedata",
  };
}
