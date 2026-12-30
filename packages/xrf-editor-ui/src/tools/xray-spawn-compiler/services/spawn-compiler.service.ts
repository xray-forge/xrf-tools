import { Injectable } from "@wirestate/core";
import { BoundAction } from "@wirestate/mobx";
import { LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { xraySpawnCommands } from "@xrf/ipc/commands/xray-spawn";
import { GameSpawnRequest, SpawnListedLevel } from "@xrf/ipc/types/xray-spawn-builder";
import { SpawnBuildResult, XRAY_SPAWN_JOB_BUILD } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { describeSpawnBuildOutcome } from "@/tools/xray-spawn-compiler/lib/describe-spawn-build-outcome";

/**
 * Service that lists the levels available for a spawn and builds the spawn as a job.
 */
@Injectable()
export class SpawnCompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Levels the game data lists, each marked whether the levels directory holds it built. */
  public readonly levels: CommandOperation<Array<SpawnListedLevel>> = new CommandOperation(this.log);

  /** Build in progress. It can be cancelled between reading, building and writing; a started write finishes. */
  public readonly operation: JobOperation<SpawnBuildResult> = new JobOperation(this.log, {
    kinds: [XRAY_SPAWN_JOB_BUILD],
  });

  /**
   * Clears the level listing.
   */
  @BoundAction()
  public resetLevels(): void {
    this.levels.reset();
  }

  /**
   * Lists the levels named by the game data's `configs/game_levels.ltx`.
   *
   * The previous listing is cleared first, so a failure never leaves another directory's levels on offer.
   *
   * @param gamedata - Game data directory with the level list.
   * @param levelsRoot - Directory that contains the built levels' directories.
   */
  @LatestFlow()
  public *listLevels(gamedata: string, levelsRoot: string): TFlow {
    this.levels.reset();

    yield* this.levels.run({
      name: "List spawn levels",
      subject: levelsRoot,
      command: () => xraySpawnCommands.listLevels(gamedata, levelsRoot),
      failure: "Could not list the levels",
      // Only a warning, because the listing runs unasked when a path changes, and the form shows the error too.
      failureSeverity: ENotificationSeverity.WARNING,
    });
  }

  /**
   * Builds a game spawn and writes it.
   *
   * @param request - Levels to build from, source paths and the spawn to write.
   * @param isDltx - Whether to read the game's configs with DLTX patches, which mods built on them need.
   */
  @LeadingFlow("operation")
  public *build(request: GameSpawnRequest, isDltx: boolean): TFlow {
    this.log.info("Building spawn:", request.name, "from", request.levels ?? [], "into", request.destination);

    yield* this.operation.run({
      kind: XRAY_SPAWN_JOB_BUILD,
      invoke: (id: string, progress) => xraySpawnCommands.buildSpawn(request, isDltx, id, progress),
      describe: (outcome: IJobOutcome<SpawnBuildResult>): IJobNotice => describeSpawnBuildOutcome(request, outcome),
    });
  }
}
