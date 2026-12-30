import { formatCount } from "@xrf/format";
import { GameSpawnOutcome, GameSpawnRequest } from "@xrf/ipc/types/xray-spawn-builder";
import { SpawnBuildResult } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { Nullable } from "@xrf/types";

import { describeJobFailure, IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { countSpawnFindings } from "@/tools/xray-spawn-compiler/lib/spawn-findings";

/**
 * Describes for the notification centre how a spawn build ended.
 *
 * A build with findings is a warning, because the spawn is written with them.
 *
 * @param request - Request of the build.
 * @param outcome - Outcome of the run.
 * @returns The notice.
 */
export function describeSpawnBuildOutcome(
  request: GameSpawnRequest,
  outcome: IJobOutcome<SpawnBuildResult>
): IJobNotice {
  const { result, error } = outcome;

  if (error) {
    return describeJobFailure("Could not build the spawn", request.name, error);
  }

  const spawn: Nullable<GameSpawnOutcome> = result?.spawn ?? null;

  if (!spawn) {
    return {
      details: ["Stopped before writing; nothing was written.", request.destination ?? request.gamedata].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Stopped building the spawn",
    };
  }

  const findings: number = countSpawnFindings(spawn);

  return {
    details: [
      spawn.path,
      `${formatCount(spawn.levels.length)} levels: ${spawn.levels.join(", ")}.`,
      `${formatCount(spawn.objects)} objects, ${formatCount(spawn.artefactPoints)} artefact points, ` +
        `${formatCount(spawn.patrols)} patrols.`,
      ...(findings > 0 ? [`${formatCount(findings)} findings reported.`] : []),
    ].join("\n"),
    severity: findings > 0 ? ENotificationSeverity.WARNING : ENotificationSeverity.SUCCESS,
    title: "Built the spawn",
  };
}
