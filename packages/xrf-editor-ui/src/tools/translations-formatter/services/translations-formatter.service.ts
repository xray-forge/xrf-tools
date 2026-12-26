import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { translationsCommands } from "@xrf/ipc/commands/translations";
import { TRANSLATIONS_JOB_CHECK_FORMAT, TRANSLATIONS_JOB_FORMAT } from "@xrf/ipc/types/xrf-editor-translations";
import { TranslationFormatResult } from "@xrf/ipc/types/xrf-translation";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeFormatOutcome } from "@/tools/translations-formatter/lib/describe-format-outcome";

/**
 * Service that runs the translations formatter and holds its result.
 */
@Injectable()
export class TranslationsFormatterService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public readonly operation: JobOperation<TranslationFormatResult> = new JobOperation(this.log, {
    kinds: [TRANSLATIONS_JOB_CHECK_FORMAT, TRANSLATIONS_JOB_FORMAT],
  });

  /**
   * Formats the translation sources of a directory, or only reports those that need it.
   *
   * Line endings are kept, so a run never changes every file of a tree by accident.
   *
   * @param directory - Directory of JSON translation sources.
   * @param isCheck - Whether to report the formatting without writing.
   */
  @LeadingFlow("operation")
  public *format(directory: string, isCheck: boolean): TFlow {
    this.log.info("Formatting translations:", directory, isCheck);

    yield* this.operation.run({
      kind: isCheck ? TRANSLATIONS_JOB_CHECK_FORMAT : TRANSLATIONS_JOB_FORMAT,
      invoke: (id: string, progress) =>
        isCheck
          ? translationsCommands.checkProjectFormat({ directory, lineEndings: null }, id, progress)
          : translationsCommands.formatProject({ directory, lineEndings: null }, id, progress),
      describe: (outcome: IJobOutcome<TranslationFormatResult>): IJobNotice =>
        describeFormatOutcome(directory, isCheck, outcome),
    });
  }
}
