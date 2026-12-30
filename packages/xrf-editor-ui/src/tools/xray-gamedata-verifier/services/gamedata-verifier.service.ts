import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { xrayGamedataCommands } from "@xrf/ipc/commands/xray-gamedata";
import { GamedataVerifySummary, XRAY_GAMEDATA_JOB_VERIFY } from "@xrf/ipc/types/xrf-editor-xray-gamedata";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeGamedataVerifyOutcome } from "@/tools/xray-gamedata-verifier/lib/describe-gamedata-verify-outcome";
import { IGamedataVerification } from "@/tools/xray-gamedata-verifier/lib/gamedata-verification";

/**
 * Service that verifies a gamedata root as a job and keeps its result.
 */
@Injectable()
export class GamedataVerifierService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly operation: JobOperation<GamedataVerifySummary> = new JobOperation(this.log, {
    kinds: [XRAY_GAMEDATA_JOB_VERIFY],
  });

  /**
   * Runs every check over a gamedata root.
   *
   * @param verification - Root to verify, whether warnings fail it, and the engine it is meant for.
   */
  @LeadingFlow("operation")
  public *verify(verification: IGamedataVerification): TFlow {
    const { root, isStrict } = verification;

    this.log.info("Verifying gamedata:", root, isStrict);

    yield* this.operation.run({
      kind: XRAY_GAMEDATA_JOB_VERIFY,
      // Null runs every check.
      invoke: (id: string, progress) =>
        xrayGamedataCommands.verifyProject({ ...verification, checks: null }, id, progress),
      describe: (outcome: IJobOutcome<GamedataVerifySummary>): IJobNotice =>
        describeGamedataVerifyOutcome(root, outcome),
    });
  }
}
