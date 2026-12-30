import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LevelCompileRequest } from "@xrf/ipc/types/xray-level-compiler";
import { LevelBuildRequest } from "@xrf/ipc/types/xray-level-rawdata";
import { LevelBuildResult, LEVELS_JOB_BUILD } from "@xrf/ipc/types/xrf-editor-levels";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeBuildOutcome } from "@/tools/xray-level-compiler/lib/describe-build-outcome";

/**
 * Service that builds a scene into a level directory and compiles it, as one job.
 */
@Injectable()
export class LevelCompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Build job. Cancelling stops the build before it writes, or the compile during a step, which keeps what is written.
   */
  public readonly operation: JobOperation<LevelBuildResult> = new JobOperation(this.log, {
    kinds: [LEVELS_JOB_BUILD],
  });

  /**
   * Builds a Level Editor scene into a level directory, then compiles it unless `compile` is null.
   */
  @LeadingFlow("operation")
  public *build(request: LevelBuildRequest, compile: Nullable<LevelCompileRequest>): TFlow {
    this.log.info("Building:", request.source, "to", request.destination, "compiling:", compile?.steps ?? []);

    yield* this.operation.run({
      kind: LEVELS_JOB_BUILD,
      invoke: (id: string, progress) => levelsCommands.buildLevel(request, compile, id, progress),
      describe: (outcome: IJobOutcome<LevelBuildResult>): IJobNotice => describeBuildOutcome(request, outcome),
    });
  }
}
