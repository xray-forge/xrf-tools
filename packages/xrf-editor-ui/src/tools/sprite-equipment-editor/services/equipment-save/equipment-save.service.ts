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

/** What a save writing over the sheet file asks a person to confirm. */
export interface IEquipmentSaveConfirmation {
  /** The sheet file written over. */
  file: string;
  /** The new sheet its pictures come from, or none where only slots move. */
  made: Nullable<IEquipmentMadeSheet>;
  /** Pixels a cell of the sheet has as its configs say. */
  cellSize: number;
  /** Slots laid elsewhere. */
  moved: number;
  /** Pictures pasted over slots. */
  pasted: number;
  /** The sheet's whole cells from now on, or null where they stay. */
  size: Nullable<EquipmentSheetSize>;
}

/** A confirmation asked, and how its answer is told to the save waiting for it. */
interface IEquipmentSaveQuestion extends IEquipmentSaveConfirmation {
  answer: (isConfirmed: boolean) => void;
}

/**
 * How the open sheet is written. Save writes every change over the sheet and its configs, all or none, asking first
 * where that writes over the sheet file; Save as writes the sheet as shown to a file of its own, and nothing else. The
 * document it publishes to the shell saves through here, so the toolbar, a keybind and the leave prompt ask alike.
 */
@Injectable()
export class EquipmentSaveService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The document as the shell sees it, whose save is this service's. */
  public readonly published: WrittenDocument<IEquipmentSource>;

  /** The last save. */
  public readonly saving: CommandOperation<EquipmentItemsSaved> = new CommandOperation(this.log);

  /** The last save to a file of its own. */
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

  /** What a save waits for a person to confirm, or null while none does. */
  public get confirmation(): Nullable<IEquipmentSaveConfirmation> {
    return this.question;
  }

  /** Whether the sheet can be written as it is shown: it is open, and a new sheet it takes is drawn as edited. */
  @Computed()
  public get isSheetReady(): boolean {
    return (
      this.editorService.sprite.snapshot !== null && (this.documentService.made === null || this.draftService.isReady)
    );
  }

  /** Whether the sheet can be written to a file of its own now. */
  @Computed()
  public get canSaveAs(): boolean {
    const { document } = this.documentService;

    return document.source !== null && this.isSheetReady && !this.savingAs.isLoading && !document.isSaving;
  }

  /** Writes what is unsaved, asking first where that writes over the sheet file. */
  @KeybindCommand(SAVE_EQUIPMENT_SPRITE_KEYBIND_COMMAND, {
    isEnabled: (service: EquipmentSaveService) => service.published.canSave,
  })
  public save(): Promise<boolean> {
    return this.published.save();
  }

  /**
   * Asks for a file, and writes the sheet as it is shown there; the open sheet and the configs stay as they are, so a
   * file read as the sheet is refused.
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
    // Only now, as an item drawn again while the dialog was open made another new sheet of the one shown.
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
   * @param isConfirmed - Whether the save waiting writes over the sheet file, or writes nothing.
   */
  @BoundAction()
  public answer(isConfirmed: boolean): void {
    this.question?.answer(isConfirmed);
  }

  /**
   * Writes every change, all or none: how items are drawn and where they lie into their configs, and the sheet where
   * its pictures or slots change, once a person confirms writing over it. Then takes every item read as the files say
   * once written, as those following one of them changed too, and the sheet as read again where it was written.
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

    // The sheet as it stands once the files moved, so its items are not read again for the commit.
    return this.documentService.toRead(this.editorService.sprite.snapshot ?? sheet, source, completion.result.read);
  }

  /**
   * Asks a person whether to write over the sheet file, and waits for the answer.
   *
   * @param confirmation - What the save writes.
   * @returns Whether to.
   */
  private *confirm(confirmation: IEquipmentSaveConfirmation): TFlow<boolean> {
    try {
      return yield* call(
        new Promise<boolean>((resolve: (isConfirmed: boolean) => void) => {
          this.ask({ ...confirmation, answer: resolve });
        })
      );
    } finally {
      // Also reached where the document is closed while the question is open.
      this.ask(null);
    }
  }

  @BoundAction()
  private ask(question: Nullable<IEquipmentSaveQuestion>): void {
    this.question = question;
  }

  /**
   * @returns The new sheet a save writes the pictures of, or null for the file's own.
   */
  private takeDraftId(): Nullable<SessionId> {
    return this.documentService.made ? this.draftService.draftId : null;
  }
}
