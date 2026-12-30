import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { xrayGamedataCommands } from "@xrf/ipc/commands/xray-gamedata";
import {
  GamedataDecompileRequest,
  GamedataDecompileSummary,
  XRAY_GAMEDATA_JOB_DECOMPILE,
} from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeGamedataDecompileOutcome } from "@/tools/xray-gamedata-decompiler/lib/describe-gamedata-decompile-outcome";

/**
 * Service that decompiles a gamedata as a job and keeps its result.
 */
@Injectable()
export class GamedataDecompilerService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Decompile job. Cancelling stops it before it writes, so the rawdata stays as it was. */
  public readonly operation: JobOperation<GamedataDecompileSummary> = new JobOperation(this.log, {
    kinds: [XRAY_GAMEDATA_JOB_DECOMPILE],
  });

  /**
   * Decompiles a whole gamedata into a rawdata tree.
   *
   * @param request - Gamedata to read and rawdata to write.
   */
  @LeadingFlow("operation")
  public *decompile(request: GamedataDecompileRequest): TFlow {
    this.log.info("Decompiling gamedata:", request.gamedata, "into", request.rawdata);

    yield* this.operation.run({
      kind: XRAY_GAMEDATA_JOB_DECOMPILE,
      invoke: (id: string, progress) => xrayGamedataCommands.decompile(request, id, progress),
      describe: (outcome: IJobOutcome<GamedataDecompileSummary>): IJobNotice =>
        describeGamedataDecompileOutcome(request, outcome),
    });
  }
}
