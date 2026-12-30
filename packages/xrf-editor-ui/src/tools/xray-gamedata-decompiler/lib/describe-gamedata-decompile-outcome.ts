import { formatCount } from "@xrf/format";
import { AssetTally, GamedataDecompileResult } from "@xrf/ipc/types/xray-asset-pipeline";
import { GamedataDecompileRequest, GamedataDecompileSummary } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Counts the files of a decompile that need attention, as the command line does.
 *
 * @param result - Result of the decompile.
 * @returns Number of files to look at before the tree is the whole source of the gamedata.
 */
export function countDecompileFindings(result: GamedataDecompileResult): number {
  return result.refused.length + result.incomplete.length + result.orphans.length;
}

/**
 * Describes a finished gamedata decompile for the notification centre.
 *
 * A successful decompile is a warning when files need attention: the tree is written, but it is not yet the whole
 * source of the gamedata.
 *
 * @param request - Request of the decompile.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeGamedataDecompileOutcome(
  request: GamedataDecompileRequest,
  outcome: IJobOutcome<GamedataDecompileSummary>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not decompile the gamedata", request.gamedata, error);
  }

  if (result?.outcome === EJobOutcome.CANCELLED || !result?.result) {
    return {
      details: ["Stopped before writing; the rawdata is as it was.", request.gamedata].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped decompiling the gamedata",
    };
  }

  const totals: AssetTally = sumAssetTallies(result.result.rules);
  const findings: number = countDecompileFindings(result.result);

  return {
    details: [
      request.gamedata,
      request.rawdata,
      `${formatCount(totals.written)} file(s) written, ${formatCount(totals.unchanged)} unchanged.`,
      ...(findings > 0 ? [`${formatCount(findings)} file(s) to look at.`] : []),
    ].join("\n"),
    severity: findings > 0 ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: "Decompiled the gamedata",
  };
}
