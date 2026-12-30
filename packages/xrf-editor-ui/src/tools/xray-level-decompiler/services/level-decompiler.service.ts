import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LevelDecompileRequest } from "@xrf/ipc/types/xray-level-rawdata";
import { LevelDecompileResult, LEVELS_JOB_DECOMPILE } from "@xrf/ipc/types/xrf-editor-levels";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeDecompileOutcome } from "@/tools/xray-level-decompiler/lib/describe-decompile-outcome";

/**
 * Service that decompiles a level as a job and keeps its result.
 */
@Injectable()
export class LevelDecompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Decompile job. Cancelling stops it between steps, before anything is written. */
  public readonly operation: JobOperation<LevelDecompileResult> = new JobOperation(this.log, {
    kinds: [LEVELS_JOB_DECOMPILE],
  });

  /**
   * Decompiles a compiled level into a Level Editor scene on disk.
   */
  @LeadingFlow("operation")
  public *decompile(request: LevelDecompileRequest): TFlow {
    this.log.info("Decompiling:", request.source, "to", request.destination);

    yield* this.operation.run({
      kind: LEVELS_JOB_DECOMPILE,
      invoke: (id: string, progress) => levelsCommands.decompileLevel(request, id, progress),
      describe: (outcome: IJobOutcome<LevelDecompileResult>): IJobNotice => describeDecompileOutcome(request, outcome),
    });
  }
}
