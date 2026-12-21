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

/** What the files say of the open project: the project as last read. */
export type TTranslationsSource = SessionSnapshot<TranslationProjectDescriptor>;

/** The text of every cell, by its key: null for a cell with no text at all, which differs from an empty one. */
export type TTranslationCells = Record<string, Nullable<string>>;

/** The edits a save writes, by file and then language. */
export type TTranslationsEdits = Record<string, Record<string, Array<TranslationEdit>>>;

/**
 * The text of every cell of the open project, as the files say and as edited. An entry holding several lines in a file
 * shows as one text joined by the engine's literal `\n`, and is written back as lines. It knows nothing of how it is
 * saved or shown.
 */
@Injectable()
export class TranslationsDocumentService {
  /** The engine's literal line separator, which shows an entry of several lines as one editable text. */
  public static readonly LINE_BREAK: string = "\\n";

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Saved while the project is open, as read or read again. */
  public readonly document: EditedDocument<TTranslationsSource> = new EditedDocument(this.log);

  /** The text of each cell by its key, as the files say or as changed and not saved. */
  public readonly cells: IEditedPart<TTranslationCells> = this.document.part<TTranslationCells>({
    read: (source: TTranslationsSource, key: string) => this.read(source, parseTranslationCellKey(key)),
  });

  private stopFollowing: Nullable<() => void> = null;

  public constructor(private readonly translationsService: TranslationsService = inject(TranslationsService)) {}

  /** Files with a changed cell, in the order the project lists them. */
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
   * @param cell - A cell of the open project.
   * @returns Its text as edited, or null for one with none or while nothing is open.
   */
  public getText(cell: ITranslationCell): Nullable<string> {
    return this.document.source ? this.cells.get(toTranslationCellKey(cell)) : null;
  }

  /**
   * @param cell - A cell of the open project.
   * @returns Whether its text differs from what the files say.
   */
  public isEdited(cell: ITranslationCell): boolean {
    return this.cells.isEdited(toTranslationCellKey(cell));
  }

  /**
   * Changes a cell's text as one step of its own: the table commits a cell's whole text at once, so two commits to one
   * cell undo one at a time.
   *
   * @param cell - The cell.
   * @param text - Its text, or null for none at all.
   */
  @BoundAction()
  public edit(cell: ITranslationCell, text: Nullable<string>): void {
    this.document.step(`Edit ${cell.id}`, () => this.cells.change({ [toTranslationCellKey(cell)]: text }));
  }

  /**
   * @param source - What the files said as the save began.
   * @returns Every changed cell as an edit, by file and then language: lines where the files hold lines.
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

  /** Follows the project: another reading of the same opening is the same subject read again, any other a new one. */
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
   * @param source - What the files say.
   * @param cell - A cell.
   * @returns Its text as they say it, lines joined, or null for none.
   */
  private read(source: TTranslationsSource, cell: ITranslationCell): Nullable<string> {
    const variant: Nullable<TranslationVariant> = this.find(source, cell);

    return Array.isArray(variant) ? variant.join(TranslationsDocumentService.LINE_BREAK) : variant;
  }

  /**
   * @param source - What the files say.
   * @param cell - A cell.
   * @returns What they hold for it, or null for nothing.
   */
  private find(source: TTranslationsSource, cell: ITranslationCell): Nullable<TranslationVariant> {
    return source.value.files[cell.file]?.entries[cell.id]?.[cell.language] ?? null;
  }
}
