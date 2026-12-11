import { Injectable } from "@wirestate/core";
import { BoundAction } from "@wirestate/mobx";
import { LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { gamedataCommands } from "@xrf/ipc/commands/gamedata";
import { GamedataSurvey } from "@xrf/ipc/types/xrf-asset-pipeline";
import {
  GAMEDATA_JOB_COMPILE,
  GamedataCompileRequest,
  GamedataCompileSummary,
} from "@xrf/ipc/types/xrf-editor-gamedata";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { describeGamedataCompileOutcome } from "@/tools/gamedata-compiler/lib/describe-gamedata-compile-outcome";

/**
 * Surveys how a rawdata tree stands against the gamedata compiled from it, and runs a compile of the kinds and levels
 * chosen as a job.
 */
@Injectable()
export class GamedataCompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Each kind's and level's files, as up to date, changed since the last compile, or never compiled. */
  public readonly survey: CommandOperation<GamedataSurvey> = new CommandOperation(this.log);

  /** A cancel stops the run before it writes, leaving the gamedata as it was. */
  public readonly operation: JobOperation<GamedataCompileSummary> = new JobOperation(this.log, {
    kinds: [GAMEDATA_JOB_COMPILE],
  });

  /** The trees the survey was last read of, as `rawdata` and `gamedata` joined. */
  private surveyed: Nullable<string> = null;

  /** Forgets the survey, for paths it was not made for. */
  @BoundAction()
  public resetSurvey(): void {
    this.surveyed = null;
    this.survey.reset();
  }

  /**
   * Surveys the rawdata against the gamedata, building and writing nothing. A survey of other trees is cleared first,
   * so a failure never offers their kinds and levels; one of the same trees stays shown while it is read again, so the
   * form keeps what it chose from it.
   *
   * @param rawdata - The rawdata tree a decompile wrote.
   * @param gamedata - The gamedata compiled from it, or to compile it into.
   */
  @LatestFlow()
  public *surveyTrees(rawdata: string, gamedata: string): TFlow {
    const trees: string = `${rawdata}\n${gamedata}`;

    if (trees !== this.surveyed) {
      this.resetSurvey();
      this.surveyed = trees;
    }

    yield* this.survey.run({
      name: "Survey rawdata",
      subject: rawdata,
      command: () => gamedataCommands.survey(rawdata, gamedata),
      failure: "Could not survey the rawdata",
      // A warning: the survey runs as paths are named, unasked, and the form shows why beside the kinds.
      failureSeverity: ENotificationSeverity.WARNING,
    });
  }

  /**
   * Compiles the rawdata `request` names into its gamedata.
   *
   * @param request - The trees, the profile, the kinds and levels to build, and whether orphans are deleted.
   */
  @LeadingFlow("operation")
  public *compile(request: GamedataCompileRequest): TFlow {
    this.log.info("Compiling rawdata:", request.rawdata, "into", request.gamedata, request.profile, request.targets);

    yield* this.operation.run({
      kind: GAMEDATA_JOB_COMPILE,
      invoke: (id: string, progress) => gamedataCommands.compile(request, id, progress),
      describe: (outcome: IJobOutcome<GamedataCompileSummary>): IJobNotice =>
        describeGamedataCompileOutcome(request, outcome),
    });
  }
}
