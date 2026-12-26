import { inject, Injectable } from "@wirestate/core";
import { TFlow } from "@xrf/flow";
import { formatCount } from "@xrf/format";
import { translationsCommands } from "@xrf/ipc/commands/translations";
import { ETranslationSaveOutcome, TranslationSaveOutcome } from "@xrf/ipc/types/xrf-editor-translations";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { WrittenDocument } from "@/core/editing";
import { ENotificationSeverity } from "@/core/notifications/lib";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import {
  TranslationsDocumentService,
  TTranslationsEdits,
  TTranslationsSource,
} from "@/tools/translations-editor/services/translations-document";

/**
 * Service that saves the open project: every changed file in one commit, all or none.
 *
 * A save is refused when a file it writes has changed since it was read. The toolbar, the keybind and the leave prompt
 * all save through `published`.
 */
@Injectable()
export class TranslationsSaveService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Document as the shell sees it, saved by this service. */
  public readonly published: WrittenDocument<TTranslationsSource>;

  /** State of the last save. */
  public readonly saving: CommandOperation<TranslationSaveOutcome> = new CommandOperation(this.log);

  public constructor(
    private readonly translationsService: TranslationsService = inject(TranslationsService),
    private readonly documentService: TranslationsDocumentService = inject(TranslationsDocumentService)
  ) {
    this.published = new WrittenDocument(documentService.document, {
      // A project read from an archive has no file to write.
      canWrite: (source: TTranslationsSource) => source.value.isEditable,
      write: (source: TTranslationsSource) => this.write(source),
    });
  }

  /**
   * Saves the unsaved edits.
   *
   * @returns Whether nothing is left unsaved.
   */
  public save(): Promise<boolean> {
    return this.published.save();
  }

  /**
   * Writes every edited cell, then accepts the project as the commit left it.
   */
  private *write(source: TTranslationsSource): TFlow<Nullable<TTranslationsSource>> {
    const edits: TTranslationsEdits = this.documentService.listSavedEdits(source);
    const files: Array<string> = Object.keys(edits);
    const completion: TCommandCompletion<TranslationSaveOutcome> = yield* this.saving.run({
      name: "Save translations",
      subject: files.join(", "),
      command: () => translationsCommands.save(source.sessionId, edits),
      failure: "Could not save translations",
      success: (outcome: TranslationSaveOutcome) =>
        outcome.kind === ETranslationSaveOutcome.STALE
          ? {
              details: `${files.join("\n")}\nThe edits were written, but another project was opened while saving.`,
              severity: ENotificationSeverity.WARNING,
              title: "Saved into a project that is no longer open",
            }
          : {
              details: files.join("\n"),
              title: `Saved ${formatCount(files.length)} ${files.length === 1 ? "file" : "files"}`,
            },
    });

    if (completion.error !== null || completion.result.kind === ETranslationSaveOutcome.STALE) {
      return null;
    }

    // A later commit may already have been read; `accept` then keeps the newer project.
    this.translationsService.project.accept(completion.result.project);

    return this.translationsService.project.snapshot;
  }
}
