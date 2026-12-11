import { formatCount } from "@xrf/format";
import { AssetTally, GamedataDecompileResult } from "@xrf/ipc/types/xrf-asset-pipeline";
import { GamedataDecompileRequest, GamedataDecompileSummary } from "@xrf/ipc/types/xrf-editor-gamedata";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";

import { sumAssetTallies } from "@/core/gamedata/lib/asset-rules";
import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";

/**
 * @param result - What a decompile came to.
 * @returns How many files somebody has to look at before the tree is the gamedata's whole source, as the command line
 *   counts them.
 */
export function countDecompileFindings(result: GamedataDecompileResult): number {
  return result.refused.length + result.incomplete.length + result.orphans.length;
}

/**
 * What the notification centre says when a gamedata decompile ends.
 *
 * A decompile that leaves files for somebody to look at is a warning success: the tree is written, but is not yet the
 * gamedata's whole source.
 *
 * @param request - What the decompile was asked to do.
 * @param outcome - How it ended.
 * @returns What to record about it.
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
