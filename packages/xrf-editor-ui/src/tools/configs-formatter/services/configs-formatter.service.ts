import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { configsCommands } from "@xrf/ipc/commands/configs";
import { CONFIGS_JOB_CHECK_FORMAT, CONFIGS_JOB_FORMAT, ConfigsFormatRequest } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxProjectFormatResult } from "@xrf/ipc/types/xrf-ltx-project";
import { Logger } from "@xrf/logging";

import { createRoots } from "@/core/assets/lib/roots";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeFormatOutcome } from "@/tools/configs-formatter/lib/describe-format-outcome";

/**
 * Service that runs the configs formatter and holds its result.
 */
@Injectable()
export class ConfigsFormatterService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly operation: JobOperation<LtxProjectFormatResult> = new JobOperation(this.log, {
    kinds: [CONFIGS_JOB_CHECK_FORMAT, CONFIGS_JOB_FORMAT],
  });

  /**
   * Formats every LTX file of a directory, or only reports the files that need it.
   *
   * The two runs are different job kinds, so other views can tell them apart.
   *
   * @param directory - Configs directory to format.
   * @param isCheck - Whether to report the formatting without writing.
   */
  @LeadingFlow("operation")
  public *format(directory: string, isCheck: boolean): TFlow {
    this.log.info("Formatting:", directory, isCheck);

    const request: ConfigsFormatRequest = { roots: createRoots([directory]), prefix: null };

    yield* this.operation.run({
      kind: isCheck ? CONFIGS_JOB_CHECK_FORMAT : CONFIGS_JOB_FORMAT,
      invoke: (id: string, progress) =>
        isCheck
          ? configsCommands.checkDirectoryFormat(request, id, progress)
          : configsCommands.formatDirectory(request, id, progress),
      describe: (outcome: IJobOutcome<LtxProjectFormatResult>): IJobNotice =>
        describeFormatOutcome(directory, isCheck, outcome),
    });
  }
}
