import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Observable, reaction } from "@wirestate/mobx";
import { TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";

import { ITranslationCell, parseTranslationCellKey } from "@/tools/translations-editor/lib/translation-cell";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";

/**
 * What the table shows: the file, the language translated from and into, and the entry selected. Each stays while the
 * project still holds it; an undo or a redo shows the first cell it changed.
 */
@Injectable()
export class TranslationsTableService {
  @Observable()
  public file: Nullable<string> = null;

  /** The language translated from. */
  @Observable()
  public reference: string = "";

  /** The language translated into, whose cells are edited. */
  @Observable()
  public target: string = "";

  /** The entry selected in the file shown. */
  @Observable()
  public entry: Nullable<string> = null;

  /** How many times a step has shown its entry, so the table brings it into view even where it was selected already. */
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
   * Shows a file; an entry selected in another goes.
   *
   * @param file - The file to show, or null for none.
   */
  @BoundAction()
  public showFile(file: Nullable<string>): void {
    if (file !== this.file) {
      this.file = file;
      this.entry = null;
    }
  }

  /** Shows no file, and so selects no entry; the project, its edits and the languages stay. */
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
   * @param entry - An entry of the file shown.
   * @returns Its cell in the language translated into, or null while no file is shown.
   */
  public toTargetCell(entry: string): Nullable<ITranslationCell> {
    return this.file ? { file: this.file, language: this.target, id: entry } : null;
  }

  /** Keeps what is shown where the project still holds it, the first file and languages otherwise. */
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
   * Shows the first cell an undo or a redo changed: its file, its language as the one translated into, and its entry.
   *
   * @param keys - The cells it changed.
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
