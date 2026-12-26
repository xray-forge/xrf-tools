import { Injectable } from "@wirestate/core";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { translationsCommands } from "@xrf/ipc/commands/translations";
import { TRANSLATIONS_JOB_PARSE } from "@xrf/ipc/types/xrf-editor-translations";
import { ETranslationLanguage, TranslationParseResult } from "@xrf/ipc/types/xrf-translation";
import { Logger } from "@xrf/logging";

import { IJobNotice, IJobOutcome } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { describeTranslationParseOutcome } from "@/tools/translations-parser/lib/describe-parse-outcome";

/**
 * Service that runs the translation import and holds its result.
 */
@Injectable()
export class TranslationsParserService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Import job. Each source is replaced whole, so a cancelled import leaves complete sources and the rest untouched.
   */
  public readonly operation: JobOperation<TranslationParseResult> = new JobOperation(this.log, {
    kinds: [TRANSLATIONS_JOB_PARSE],
  });

  /**
   * Imports raw string tables of one language into JSON sources.
   *
   * @param sources - Tree holding the raw tables.
   * @param language - Language to file every entry under.
   * @param outputDirectory - Directory to write the JSON sources to.
   * @param isOverwrite - Whether imported text may replace different existing text.
   * @param isDryRun - Whether to compute the result without writing it.
   */
  @LeadingFlow("operation")
  public *parse(
    sources: string,
    language: ETranslationLanguage,
    outputDirectory: string,
    isOverwrite: boolean,
    isDryRun: boolean
  ): TFlow {
    this.log.info("Importing translations:", sources, language, outputDirectory);

    yield* this.operation.run({
      kind: TRANSLATIONS_JOB_PARSE,
      invoke: (id: string, progress) =>
        translationsCommands.parseProject(
          {
            // The raw tables are often inside a game directory, so its installation is mounted to read them as the
            // engine would.
            roots: { asset: null, roots: [{ path: sources, mode: "containingInstallation" }] },
            language,
            prefix: null,
            outputDirectory,
            file: null,
            isOverwrite,
            isDryRun,
          },
          id,
          progress
        ),
      describe: (outcome: IJobOutcome<TranslationParseResult>): IJobNotice =>
        describeTranslationParseOutcome(outputDirectory, outcome),
    });
  }
}
