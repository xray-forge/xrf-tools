import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { translationsCommands } from "@xrf/ipc/commands/translations";
import { TRANSLATIONS_JOB_BUILD } from "@xrf/ipc/types/xrf-editor-translations";
import { ETranslationLanguage, TranslationBuildResult } from "@xrf/ipc/types/xrf-translation";
import { Logger } from "@xrf/logging";

import { createRoots } from "@/core/assets/lib/roots";
import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeTranslationBuildOutcome } from "@/tools/translations-builder/lib/describe-build-outcome";

/**
 * Service that runs the translation build and holds its result, which survives a window reload.
 */
@Injectable()
export class TranslationsBuilderService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Build job. A cancelled build leaves complete string tables, and another build adds the missing ones. */
  public readonly operation: JobOperation<TranslationBuildResult> = new JobOperation(this.log, {
    kinds: [TRANSLATIONS_JOB_BUILD],
  });

  /**
   * Builds string tables for each language from the translation sources of a tree.
   *
   * @param sources - Source tree to build.
   * @param language - Language to build, or `all`.
   * @param outputDirectory - Directory to write the string tables to.
   * @param isSorted - Whether to sort the entries of each table.
   */
  @LeadingFlow("operation")
  public *build(sources: string, language: ETranslationLanguage, outputDirectory: string, isSorted: boolean): TFlow {
    this.log.info("Building translations:", sources, language, outputDirectory);

    yield* this.operation.run({
      kind: TRANSLATIONS_JOB_BUILD,
      invoke: (id: string, progress) =>
        translationsCommands.buildProject(
          { roots: createRoots([sources]), prefix: null, language, outputDirectory, isSorted },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<TranslationBuildResult>): IJobNotice =>
        describeTranslationBuildOutcome(outputDirectory, outcome),
    });
  }
}
