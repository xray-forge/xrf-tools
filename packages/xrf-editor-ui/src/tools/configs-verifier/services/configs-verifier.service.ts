import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { CONFIGS_JOB_VERIFY } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxProjectVerifyResult } from "@xrf/ipc/types/xrf-ltx-project";
import { Logger } from "@xrf/logging";

import { createRoots } from "@/core/assets/lib/roots";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeVerifyOutcome } from "@/tools/configs-verifier/lib/describe-verify-outcome";

/**
 * Service that runs the configs verifier and holds its result.
 */
@Injectable()
export class ConfigsVerifierService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly operation: JobOperation<LtxProjectVerifyResult> = new JobOperation(this.log, {
    kinds: [CONFIGS_JOB_VERIFY],
  });

  /**
   * Verifies every LTX file of a directory.
   *
   * @param directory - Configs directory to verify.
   * @param isDltx - Whether to resolve with the DLTX dialect, which applies a `mod_<base>_*.ltx` file to its base
   *   config instead of reading it as a config.
   * @param isStrict - Whether to also report what breaks only on a case-sensitive file system, such as an include
   *   naming a file in another case.
   */
  @LeadingFlow("operation")
  public *verify(directory: string, isDltx: boolean, isStrict: boolean): TFlow {
    this.log.info("Verifying:", directory);

    yield* this.operation.run({
      kind: CONFIGS_JOB_VERIFY,
      invoke: (id: string, progress) =>
        configsCommands.verifyDirectory(
          { roots: createRoots([directory]), prefix: null, isDltx, isStrict },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<LtxProjectVerifyResult>): IJobNotice => describeVerifyOutcome(directory, outcome),
    });
  }
}
