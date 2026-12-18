import { inject, Injectable } from "@wirestate/core";
import { comparer, Computed } from "@wirestate/mobx";
import { LeadingFlow, TFlow } from "@xrf/flow";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import {
  EEquipmentPictureSource,
  EquipmentDraftEntry,
  EquipmentPictureSource,
} from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { IEquipmentSheetPicture, isCellInRect, isSameRect, TEquipmentCell } from "@/core/sprite-equipment/lib";
import {
  COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
  PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND,
} from "@/tools/sprite-equipment-editor/commands";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentDocumentService, IEquipmentPaste } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import {
  EquipmentPictureService,
  IEquipmentPictureSlot,
} from "@/tools/sprite-equipment-editor/services/equipment-picture";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** The items lying in one slot of the sheet shown, and its cells. */
interface IEquipmentShownSlot {
  sections: ReadonlyArray<string>;
  cells: Rect<number>;
}

/**
 * Copying the picture the selected slot shows, pixel for pixel, and pasting the clipboard's over it. The backend
 * reads and writes the clipboard itself, so a picture never crosses to the page and back.
 */
@Injectable()
export class EquipmentClipboardService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The last copy. */
  public readonly copying: CommandOperation<null> = new CommandOperation(this.log);

  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly pictureService: EquipmentPictureService = inject(EquipmentPictureService),
    private readonly viewService: EquipmentSheetViewService = inject(EquipmentSheetViewService)
  ) {}

  /** The slot of the selected cell, where its items lie here, or null where none lies there. */
  @Computed()
  public get selected(): Nullable<IEquipmentShownSlot> {
    const cell: Nullable<TEquipmentCell> = this.gridService.selectedCell;
    const { sprites } = this.documentService;
    const found: Maybe<EquipmentSprite> = cell
      ? sprites.find(({ cells }: EquipmentSprite) => isCellInRect(cells, cell))
      : undefined;

    return found
      ? {
          cells: found.cells,
          sections: sprites
            .filter(({ cells }: EquipmentSprite) => isSameRect(cells, found.cells))
            .map(({ section }: EquipmentSprite) => section),
        }
      : null;
  }

  /** Where the picture the selected slot shows is held, or null where none is shown there. */
  @Computed()
  public get source(): Nullable<EquipmentPictureSource> {
    const slot: Nullable<IEquipmentShownSlot> = this.selected;

    if (!slot) {
      return null;
    }

    const paste: Maybe<IEquipmentPaste> = slot.sections
      .map((section: string) => this.pictureService.findPaste(section))
      .find((it: Nullable<IEquipmentPaste>): it is IEquipmentPaste => it !== null);

    if (paste) {
      return { kind: EEquipmentPictureSource.PASTED, pictureId: paste.pictureId };
    }

    if (this.viewService.isDraftShown) {
      return this.findDraftSource();
    }

    const sheetId: Maybe<SessionId> = this.editorService.sprite.snapshot?.sessionId;
    const read: Maybe<EquipmentSprite> = this.editorService.sprite.value?.sprites.find(
      ({ section }: EquipmentSprite) => section === slot.sections[0]
    );

    return sheetId && read ? { cells: read.cells, kind: EEquipmentPictureSource.SHEET, sheetId } : null;
  }

  /** The slot a paste goes over, or null where none can be pasted. */
  @Computed()
  public get target(): Nullable<IEquipmentPictureSlot> {
    const slot: Nullable<IEquipmentShownSlot> = this.selected;
    const shown: Nullable<IEquipmentSheetPicture> = this.viewService.shown;

    if (!slot || !shown || !this.gridService.canMove || this.pictureService.pasting.isLoading) {
      return null;
    }

    return {
      height: slot.cells.height * shown.cellSize,
      sections: slot.sections,
      width: slot.cells.width * shown.cellSize,
    };
  }

  /** Puts the picture the selected slot shows on the clipboard. */
  @KeybindCommand(COPY_EQUIPMENT_PICTURE_KEYBIND_COMMAND, {
    isEnabled: (service: EquipmentClipboardService) => service.source !== null && !service.copying.isLoading,
  })
  @LeadingFlow()
  public *copy(): TFlow {
    const source: Nullable<EquipmentPictureSource> = this.source;

    if (!source) {
      return;
    }

    yield* this.copying.run({
      command: () => spriteEquipmentCommands.copyPicture({ source }),
      failure: "Could not copy the picture",
      name: "Copy picture",
      subject: this.selected?.sections.join(", "),
      success: () => ({ title: `Copied the picture of ${this.selected?.sections[0] ?? "the slot"}` }),
    });
  }

  /** Gives the selected slot the clipboard's picture. */
  @KeybindCommand(PASTE_EQUIPMENT_PICTURE_KEYBIND_COMMAND, {
    isEnabled: (service: EquipmentClipboardService) => service.target !== null,
  })
  public paste(): void {
    const target: Nullable<IEquipmentPictureSlot> = this.target;

    if (target) {
      void this.pictureService.paste(target);
    }
  }

  /** The image of the new sheet the selected slot of it shows. */
  private findDraftSource(): Nullable<EquipmentPictureSource> {
    const slot: Nullable<IEquipmentDraftSlot> = this.viewService.selectedSlot;
    const draftId: Nullable<SessionId> = this.draftService.draftId;
    const entry: Maybe<EquipmentDraftEntry> = slot
      ? [...(this.draftService.draft?.entries ?? [])]
          .reverse()
          .find(
            ({ picture }: EquipmentDraftEntry) =>
              comparer.structural(picture.sections, slot.picture.sections) &&
              comparer.structural(picture.content, slot.picture.content)
          )
      : undefined;

    return draftId && entry ? { draftId, imageId: entry.imageId, kind: EEquipmentPictureSource.DRAFT } : null;
  }
}
