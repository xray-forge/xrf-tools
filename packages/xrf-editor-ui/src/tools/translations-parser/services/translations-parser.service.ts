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
 * The translation import and what it wrote.
 */
@Injectable()
export class TranslationsParserService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Each source uses a staged replace, so cancellation leaves written sources complete and the rest untouched. */
  public readonly operation: JobOperation<TranslationParseResult> = new JobOperation(this.log, {
    kinds: [TRANSLATIONS_JOB_PARSE],
  });

  /**
   * Imports one language's raw string tables into JSON sources.
   *
   * @param sources - Tree holding the raw tables.
   * @param language - Language every entry read is filed under.
   * @param outputDirectory - Directory the JSON sources are written into.
   * @param isOverwrite - Whether incoming text may replace existing text that differs.
   * @param isDryRun - Whether to compute the answer without writing it.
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
            // Mounted through the containing installation rather than the shared root builder: raw string tables are
            // read where the engine would find them, which for an import is commonly a tree inside a game directory.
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
