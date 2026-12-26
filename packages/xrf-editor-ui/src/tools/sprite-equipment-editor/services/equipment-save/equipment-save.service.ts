import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { call, LeadingFlow, TFlow } from "@xrf/flow";
import { formatCount } from "@xrf/format";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import {
  EquipmentItemPaste,
  EquipmentItemsSaved,
  EquipmentSpriteMetadata,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { ItemRenderChange } from "@xrf/ipc/types/xrf-icon-renderer";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EquipmentSheetSize } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { WrittenDocument } from "@/core/editing";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { toFormatFilters } from "@/core/path/file-filters";
import { askToSave } from "@/core/path/native-dialog";
import { describeEquipmentSheet } from "@/core/sprite-equipment/lib";
import {
  SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND,
  SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND,
} from "@/tools/sprite-equipment-editor/commands";
import {
  EquipmentDocumentService,
  IEquipmentMadeSheet,
  IEquipmentSource,
} from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Changes to the sheet file that the user confirms before a save overwrites it.
 */
export interface IEquipmentSaveConfirmation {
  /** Path of the overwritten sheet. */
  file: string;
  /** New sheet the pictures come from, or null when the file keeps its own. */
  made: Nullable<IEquipmentMadeSheet>;
  /** Pixels per cell in the configs. */
  cellSize: number;
  /** Number of moved slots. */
  moved: number;
  /** Number of pasted pictures. */
  pasted: number;
  /** New size in whole cells, or null when it is unchanged. */
  size: Nullable<EquipmentSheetSize>;
}

/**
 * Open confirmation, with the callback that answers the waiting save.
 */
interface IEquipmentSaveQuestion extends IEquipmentSaveConfirmation {
  answer: (isConfirmed: boolean) => void;
}

/**
 * Service that writes the open sheet.
 *
 * Save writes every change to the sheet and the configs, all or none, and asks before it overwrites the sheet file.
 * Save as only writes the shown sheet to another file. The toolbar, the keybind and the leave prompt all save through
 * `published`, so they ask the same way.
 */
@Injectable()
export class EquipmentSaveService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Document the shell sees, saved through this service. */
  public readonly published: WrittenDocument<IEquipmentSource>;

  /** Last save. */
  public readonly saving: CommandOperation<EquipmentItemsSaved> = new CommandOperation(this.log);

  /** Last save to another file. */
  public readonly savingAs: CommandOperation<null> = new CommandOperation(this.log);

  @RefObservable()
  private question: Nullable<IEquipmentSaveQuestion> = null;

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService)
  ) {
    this.published = new WrittenDocument(documentService.document, {
      canWrite: (source: IEquipmentSource) => this.isSheetReady && !source.sheet.value.open.isDltx,
      write: (source: IEquipmentSource) => this.write(source),
    });
  }

  /**
   * Confirmation a save is waiting for, or null.
   */
  public get confirmation(): Nullable<IEquipmentSaveConfirmation> {
    return this.question;
  }

  /**
   * Whether the sheet can be written as shown: it is open, and a new sheet in use is drawn with every edit.
   */
  @Computed()
  public get isSheetReady(): boolean {
    return (
      this.editorService.sprite.snapshot !== null && (this.documentService.made === null || this.draftService.isReady)
    );
  }

  /**
   * Whether the sheet can be saved to another file now.
   */
  @Computed()
  public get canSaveAs(): boolean {
    const { document } = this.documentService;

    return document.source !== null && this.isSheetReady && !this.savingAs.isLoading && !document.isSaving;
  }

  /**
   * Saves the unsaved changes, asking before it overwrites the sheet file.
   */
  @KeybindCommand(SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND, {
    isEnabled: (service: EquipmentSaveService) => service.published.canSave,
  })
  public save(): Promise<boolean> {
    return this.published.save();
  }

  /**
   * Asks for a file and writes the shown sheet to it.
   *
   * The open sheet and the configs stay unchanged, so the backend refuses a file that the sheet is read from.
   */
  @KeybindCommand(SAVE_EQUIPMENT_SPRITE_AS_KEYBIND_COMMAND, {
    isEnabled: (service: EquipmentSaveService) => service.canSaveAs,
  })
  @LeadingFlow()
  public *saveAs(): TFlow {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;
    const source: Nullable<IEquipmentSource> = this.documentService.document.source;

    if (!sheet || !source || !this.canSaveAs) {
      return;
    }

    const path: Nullable<string> = yield* call(
      askToSave({
        filters: toFormatFilters([EXrayExtension.DDS, EXrayExtension.PNG], (format: EXrayExtension) =>
          format === EXrayExtension.DDS ? "Texture" : "PNG image"
        ),
        start: sheet.value.location.writeTarget,
        title: "Save the sheet as",
      })
    );
    // Read after the dialog, because a redraw while it was open replaces the new sheet's session.
    const draftId: Nullable<SessionId> = this.takeDraftId();

    if (!path || !this.isSheetReady) {
      return;
    }

    yield* this.savingAs.run({
      command: () =>
        spriteEquipmentCommands.saveSheetAs({
          draftId,
          edits: this.documentService.listSavedEdits(source),
          pastes: this.documentService.listSavedPastes(),
          path,
          sheetId: sheet.sessionId,
        }),
      failure: "Could not save the sheet",
      name: "Save equipment sheet as",
      subject: path,
      success: () => ({ details: path, title: "Saved the equipment sheet" }),
    });
  }

  /**
   * Answers the open confirmation.
   *
   * @param isConfirmed - Whether to overwrite the sheet file; otherwise the save writes nothing.
   */
  @BoundAction()
  public answer(isConfirmed: boolean): void {
    this.question?.answer(isConfirmed);
  }

  /**
   * Writes every change, all or none, and asks first when the sheet file is overwritten.
   *
   * Every known item is read again after the write, because items that follow a changed one change too. The sheet is
   * read again when it was written.
   */
  private *write(source: IEquipmentSource): TFlow<Nullable<IEquipmentSource>> {
    const sheet: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.editorService.sprite.snapshot;

    if (!sheet) {
      return null;
    }

    const { made, moves, size } = this.documentService;
    const pastes: Array<EquipmentItemPaste> = this.documentService.listSavedPastes();
    const isSheetWritten: boolean = made !== null || moves.length > 0 || size !== null || pastes.length > 0;
    const draftId: Nullable<SessionId> = this.takeDraftId();
    const renders: Array<ItemRenderChange> = this.documentService.listRenderChanges(source);
    const confirmation: IEquipmentSaveConfirmation = {
      cellSize: sheet.value.cellSize,
      file: sheet.value.location.writeTarget ?? describeEquipmentSheet(sheet.value.open.sheet),
      made,
      moved: moves.length,
      pasted: new Set(pastes.map(({ pictureId }: EquipmentItemPaste) => pictureId)).size,
      size,
    };

    if (isSheetWritten && !(yield* this.confirm(confirmation))) {
      return null;
    }

    const completion: TCommandCompletion<EquipmentItemsSaved> = yield* this.saving.run({
      command: async () =>
        spriteEquipmentCommands.saveItems({
          draftId,
          edits: this.documentService.listSavedEdits(source),
          pastes,
          renders,
          sections: [...source.items.keys()],
          sheetId: sheet.sessionId,
        }),
      failure: "Could not save the equipment sheet",
      name: "Save items",
      subject: [
        ...renders.map((change: ItemRenderChange) => change.section),
        ...Object.keys(this.documentService.places.changes),
      ].join(", "),
      success: ({ files }: EquipmentItemsSaved) => ({
        details: files.join("\n"),
        title: `Saved ${formatCount(files.length)} ${files.length === 1 ? "file" : "files"}`,
      }),
    });

    if (completion.error !== null) {
      return null;
    }

    if (isSheetWritten) {
      yield* call(this.editorService.refresh());
    }

    // Uses the sheet as read after the write, so its items are not read once more.
    return this.documentService.toRead(this.editorService.sprite.snapshot ?? sheet, source, completion.result.read);
  }

  /**
   * Asks the user whether to overwrite the sheet file, and waits for the answer.
   *
   * @param confirmation - Changes to confirm.
   * @returns Whether the user agreed.
   */
  private *confirm(confirmation: IEquipmentSaveConfirmation): TFlow<boolean> {
    try {
      return yield* call(
        new Promise<boolean>((resolve: (isConfirmed: boolean) => void) => {
          this.ask({ ...confirmation, answer: resolve });
        })
      );
    } finally {
      // Also reached when the document is closed while the question is open.
      this.ask(null);
    }
  }

  @BoundAction()
  private ask(question: Nullable<IEquipmentSaveQuestion>): void {
    this.question = question;
  }

  /**
   * Returns the session of the new sheet a save takes its pictures from, or null for the file's own.
   */
  private takeDraftId(): Nullable<SessionId> {
    return this.documentService.made ? this.draftService.draftId : null;
  }
}
