import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Observable, reaction } from "@wirestate/mobx";
import { TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";

import { ITranslationCell, parseTranslationCellKey } from "@/tools/translations-editor/lib/translation-cell";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";

/**
 * Service that holds what the table shows: the file, the two languages and the selected entry.
 *
 * The file and the languages stay while the project still has them. An undo or a redo shows the first cell it changed.
 */
@Injectable()
export class TranslationsTableService {
  @Observable()
  public file: Nullable<string> = null;

  /** Language translated from. */
  @Observable()
  public reference: string = "";

  /** Language translated into, whose cells can be edited. */
  @Observable()
  public target: string = "";

  /** Selected entry of the file shown, or null when none is. */
  @Observable()
  public entry: Nullable<string> = null;

  /**
   * Counter raised when an undo or a redo shows an entry, so the table scrolls to it even when it was already selected.
   */
  @Observable()
  public revealed: number = 0;

  private followed: Array<() => void> = [];

  public constructor(
    private readonly translationsService: TranslationsService = inject(TranslationsService),
    private readonly documentService: TranslationsDocumentService = inject(TranslationsDocumentService)
  ) {}

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.translationsService.project.value, this.follow, { fireImmediately: true }),
      this.documentService.cells.onReveal(this.reveal),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
  }

  /**
   * Shows a file; another file than the current one clears the selected entry.
   *
   * @param file - File to show, or null for none.
   */
  @BoundAction()
  public showFile(file: Nullable<string>): void {
    if (file !== this.file) {
      this.file = file;
      this.entry = null;
    }
  }

  /**
   * Shows no file and clears the selected entry, keeping the edits and the languages.
   */
  @BoundAction()
  public closeFile(): void {
    this.showFile(null);
  }

  @BoundAction()
  public selectEntry(entry: string): void {
    this.entry = entry;
  }

  @BoundAction()
  public setReference(language: string): void {
    this.reference = language;
  }

  @BoundAction()
  public setTarget(language: string): void {
    this.target = language;
  }

  /**
   * Returns the cell of an entry in the target language.
   *
   * @param entry - Entry of the file shown.
   * @returns The cell, or null when no file is shown.
   */
  public toTargetCell(entry: string): Nullable<ITranslationCell> {
    return this.file ? { file: this.file, language: this.target, id: entry } : null;
  }

  /**
   * Keeps the file and the languages the project still has, and replaces the others with its first ones.
   */
  @BoundAction()
  private follow(project: Nullable<TranslationProjectDescriptor>): void {
    const files: Array<string> = Object.keys(project?.files ?? {});
    const languages: Array<string> = project?.languages ?? [];

    if (!this.file || !files.includes(this.file)) {
      this.showFile(files[0] ?? null);
    }

    this.reference = languages.includes(this.reference) ? this.reference : (languages[0] ?? "");
    this.target = languages.includes(this.target) ? this.target : (languages[1] ?? languages[0] ?? "");
  }

  /**
   * Shows the first cell an undo or a redo changed: its file, its language as the target, and its entry.
   *
   * @param keys - Keys of the changed cells.
   */
  @BoundAction()
  private reveal(keys: ReadonlyArray<string>): void {
    const { file, language, id } = parseTranslationCellKey(keys[0]);

    this.file = file;
    this.target = language;
    this.entry = id;
    this.revealed += 1;
  }
}
