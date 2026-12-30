import { Injectable } from "@wirestate/core";
import { BoundAction } from "@wirestate/mobx";
import { LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { xrayGamedataCommands } from "@xrf/ipc/commands/xray-gamedata";
import { GamedataSurvey } from "@xrf/ipc/types/xray-asset-pipeline";
import {
  GamedataCompileRequest,
  GamedataCompileSummary,
  XRAY_GAMEDATA_JOB_COMPILE,
} from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { describeGamedataCompileOutcome } from "@/tools/xray-gamedata-compiler/lib/describe-gamedata-compile-outcome";

/**
 * Service that surveys a rawdata tree against its compiled gamedata and compiles the chosen kinds and levels as a job.
 */
@Injectable()
export class GamedataCompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Files of each kind and level: up to date, changed since the last compile, or never compiled. */
  public readonly survey: CommandOperation<GamedataSurvey> = new CommandOperation(this.log);

  /** Compile job. Cancelling stops it before it writes, so the gamedata stays as it was. */
  public readonly operation: JobOperation<GamedataCompileSummary> = new JobOperation(this.log, {
    kinds: [XRAY_GAMEDATA_JOB_COMPILE],
  });

  /** Trees of the last survey, as `rawdata` and `gamedata` joined. */
  private surveyed: Nullable<string> = null;

  /**
   * Clears the survey when it does not match the form's paths.
   */
  @BoundAction()
  public resetSurvey(): void {
    this.surveyed = null;
    this.survey.reset();
  }

  /**
   * Surveys the rawdata against the gamedata without building or writing anything.
   *
   * A survey of other trees is cleared first, so a failure never offers their kinds and levels. A survey of the same
   * trees stays shown while it is read again, so the form keeps its choices.
   *
   * @param rawdata - Rawdata tree that a decompile wrote.
   * @param gamedata - Gamedata compiled from it, or the directory to compile it into.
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
      command: () => xrayGamedataCommands.survey(rawdata, gamedata),
      failure: "Could not survey the rawdata",
      // A warning, since the survey runs by itself when paths change and the form shows the reason.
      failureSeverity: ENotificationSeverity.WARNING,
    });
  }

  /**
   * Compiles a rawdata tree into its gamedata.
   *
   * @param request - Trees, profile, kinds and levels to build, and whether orphans are deleted.
   */
  @LeadingFlow("operation")
  public *compile(request: GamedataCompileRequest): TFlow {
    this.log.info("Compiling rawdata:", request.rawdata, "into", request.gamedata, request.profile, request.targets);

    yield* this.operation.run({
      kind: XRAY_GAMEDATA_JOB_COMPILE,
      invoke: (id: string, progress) => xrayGamedataCommands.compile(request, id, progress),
      describe: (outcome: IJobOutcome<GamedataCompileSummary>): IJobNotice =>
        describeGamedataCompileOutcome(request, outcome),
    });
  }
}
