import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, reaction } from "@wirestate/mobx";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import {
  ETranslationEdit,
  TranslationEdit,
  TranslationProjectDescriptor,
  TranslationVariant,
} from "@xrf/ipc/types/xrf-translation";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { EditedDocument, IEditedPart } from "@/core/editing";
import {
  ITranslationCell,
  parseTranslationCellKey,
  toTranslationCellKey,
} from "@/tools/translations-editor/lib/translation-cell";
import { TranslationsService } from "@/tools/translations-editor/services/translations";

/**
 * Content of the files: the open project as last read.
 */
export type TTranslationsSource = SessionSnapshot<TranslationProjectDescriptor>;

/**
 * Text of every cell by its key; null means no text at all, which differs from an empty one.
 */
export type TTranslationCells = Record<string, Nullable<string>>;

/**
 * Edits a save writes, by file, then by language.
 */
export type TTranslationsEdits = Record<string, Record<string, Array<TranslationEdit>>>;

/**
 * Service that holds the texts of the open project with their unsaved edits.
 *
 * An entry of several lines shows as one text joined by the engine's literal `\n`, and is saved as lines again.
 */
@Injectable()
export class TranslationsDocumentService {
  /** Literal line separator of the engine, which joins the lines of an entry into one editable text. */
  public static readonly LINE_BREAK: string = "\\n";

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Edited document over the project, open while the project is. */
  public readonly document: EditedDocument<TTranslationsSource> = new EditedDocument(this.log);

  /** Text of each cell by its key, edits included. */
  public readonly cells: IEditedPart<TTranslationCells> = this.document.part<TTranslationCells>({
    read: (source: TTranslationsSource, key: string) => this.read(source, parseTranslationCellKey(key)),
  });

  private stopFollowing: Nullable<() => void> = null;

  public constructor(private readonly translationsService: TranslationsService = inject(TranslationsService)) {}

  /**
   * Files with an edited cell, in the project's order.
   */
  @Computed()
  public get changedFiles(): Array<string> {
    const changed: Set<string> = new Set(
      Object.keys(this.cells.changes).map((key: string) => parseTranslationCellKey(key).file)
    );

    return Object.keys(this.document.source?.value.files ?? {}).filter((file: string) => changed.has(file));
  }

  @OnProvision()
  public onProvision(): void {
    this.stopFollowing = reaction(() => this.translationsService.project.snapshot, this.follow, {
      fireImmediately: true,
    });
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.stopFollowing?.();
    this.document.close();
  }

  /**
   * Returns the text of a cell, edits included.
   *
   * @param cell - Cell of the open project.
   * @returns The text, or null when it has none or nothing is open.
   */
  public getText(cell: ITranslationCell): Nullable<string> {
    return this.document.source ? this.cells.get(toTranslationCellKey(cell)) : null;
  }

  /**
   * Returns whether the text of a cell differs from the files.
   *
   * @param cell - Cell of the open project.
   */
  public isEdited(cell: ITranslationCell): boolean {
    return this.cells.isEdited(toTranslationCellKey(cell));
  }

  /**
   * Changes the text of a cell as a separate step, so two commits to one cell undo one at a time.
   *
   * @param cell - Cell to change.
   * @param text - New text, or null to remove it.
   */
  @BoundAction()
  public edit(cell: ITranslationCell, text: Nullable<string>): void {
    this.document.step(`Edit ${cell.id}`, () => this.cells.change({ [toTranslationCellKey(cell)]: text }));
  }

  /**
   * Lists the edits a save writes.
   *
   * @param source - Content of the files when the save began.
   * @returns Edit of every changed cell, by file, then by language; a text is split into lines where the file holds
   *   lines.
   */
  public listSavedEdits(source: TTranslationsSource): TTranslationsEdits {
    const edits: TTranslationsEdits = {};

    for (const [key, text] of Object.entries(this.cells.changes) as Array<[string, Maybe<Nullable<string>>]>) {
      const cell: ITranslationCell = parseTranslationCellKey(key);
      const languages: Record<string, Array<TranslationEdit>> = (edits[cell.file] ??= {});

      (languages[cell.language] ??= []).push(
        text === null || text === undefined
          ? { kind: ETranslationEdit.REMOVE, id: cell.id }
          : {
              kind: ETranslationEdit.SET,
              id: cell.id,
              value: Array.isArray(this.find(source, cell)) ? text.split(TranslationsDocumentService.LINE_BREAK) : text,
            }
      );
    }

    return edits;
  }

  /**
   * Follows the project: a new read of the same session keeps the edits, and another session starts without them.
   */
  @BoundAction()
  private follow(snapshot: Nullable<TTranslationsSource>): void {
    const source: Nullable<TTranslationsSource> = this.document.source;

    if (!snapshot) {
      this.document.close();
    } else if (!source || source.sessionId !== snapshot.sessionId) {
      this.document.open(snapshot);
    } else if (source !== snapshot) {
      this.document.rebase(snapshot);
    }
  }

  /**
   * Reads the text of a cell from the files, its lines joined.
   *
   * @param source - Content of the files.
   * @param cell - Cell to read.
   * @returns The text, or null when it has none.
   */
  private read(source: TTranslationsSource, cell: ITranslationCell): Nullable<string> {
    const variant: Nullable<TranslationVariant> = this.find(source, cell);

    return Array.isArray(variant) ? variant.join(TranslationsDocumentService.LINE_BREAK) : variant;
  }

  /**
   * Finds the value the files hold for a cell.
   *
   * @param source - Content of the files.
   * @param cell - Cell to find.
   * @returns One text or its lines, or null when there is none.
   */
  private find(source: TTranslationsSource, cell: ITranslationCell): Nullable<TranslationVariant> {
    return source.value.files[cell.file]?.entries[cell.id]?.[cell.language] ?? null;
  }
}
