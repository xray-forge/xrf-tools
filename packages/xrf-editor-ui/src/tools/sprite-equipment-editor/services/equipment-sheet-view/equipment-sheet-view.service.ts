import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, RefObservable } from "@wirestate/mobx";
import { EquipmentDraftEntry } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import {
  IEquipmentSheetPicture,
  IEquipmentSlotMove,
  isCellInRect,
  isSameRect,
  TEquipmentCell,
  toMovedPicture,
} from "@/core/sprite-equipment/lib";
import {
  findEquipmentDraftSlot,
  IEquipmentDraftSlot,
  toEquipmentDraftSlots,
} from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService, IEquipmentSlotDrag } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Which of the open sheet and the one made anew is on screen, with each slot where the document lays it and the one
 * dragged where it would go, and which slot of them is being looked at.
 */
@Injectable()
export class EquipmentSheetViewService {
  /** Whether the new sheet is shown while there is one, rather than the open one. */
  @Observable()
  public isDraftChosen: boolean = true;

  /** Whether the sheet not chosen is shown for as long as a person holds it. */
  @Observable()
  public isCompared: boolean = false;

  /** The cells of the slot last picked from a list, which tell it apart from those lying over it, drawn again or not. */
  @RefObservable()
  private picked: Nullable<Rect<number>> = null;

  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService)
  ) {}

  /** The open sheet's picture. */
  @Computed()
  public get current(): Nullable<IEquipmentSheetPicture> {
    const sprite: Nullable<IOpenEquipmentSprite> = this.editorService.spriteImage.value;

    return (
      sprite && this.toMoved({ cellSize: this.editorService.cellSize, holes: [], image: sprite.image, layers: [] })
    );
  }

  /** The new sheet's picture. */
  @Computed()
  public get next(): Nullable<IEquipmentSheetPicture> {
    const picture: Nullable<IEquipmentSheetPicture> = this.draftService.draft && this.draftService.picture.value;

    return picture && this.toMoved(picture);
  }

  /** The slots laid elsewhere than their configs lay them, and the one dragged where it would go. */
  @Computed()
  private get moves(): ReadonlyArray<IEquipmentSlotMove> {
    const drag: Nullable<IEquipmentSlotDrag> = this.gridService.drag;
    const moves: ReadonlyArray<IEquipmentSlotMove> = this.documentService.moves;

    if (!drag || isSameRect(drag.from, drag.to)) {
      return moves;
    }

    // Measured from where the configs lay it, which a slot moved before the drag is not.
    const moved: Maybe<IEquipmentSlotMove> = moves.find((move: IEquipmentSlotMove) => isSameRect(move.to, drag.from));

    return [
      ...moves.filter((move: IEquipmentSlotMove) => move !== moved),
      { from: moved?.from ?? drag.from, to: drag.to },
    ];
  }

  /** Whether it is the new sheet that is on screen. */
  @Computed()
  public get isDraftShown(): boolean {
    return this.next !== null && this.isDraftChosen !== this.isCompared;
  }

  /** The picture on screen. */
  @Computed()
  public get shown(): Nullable<IEquipmentSheetPicture> {
    return this.isDraftShown ? this.next : this.current;
  }

  /** The slots of the new sheet, where the document lays them. */
  @Computed()
  public get slots(): Array<IEquipmentDraftSlot> {
    const { moves } = this.documentService;
    const entries: ReadonlyArray<EquipmentDraftEntry> = this.draftService.draft?.entries ?? [];

    return toEquipmentDraftSlots(
      entries.map((entry: EquipmentDraftEntry) => {
        const move: Maybe<IEquipmentSlotMove> = moves.find((it: IEquipmentSlotMove) =>
          isSameRect(it.from, entry.picture.cells)
        );

        return move ? { ...entry, picture: { ...entry.picture, cells: move.to } } : entry;
      })
    );
  }

  /** The slot of the new sheet under the cell being explained. */
  @Computed()
  public get selectedSlot(): Nullable<IEquipmentDraftSlot> {
    const { slots } = this;
    const cell: Nullable<TEquipmentCell> = this.gridService.selectedCell;

    if (!cell) {
      return null;
    }

    const picked: Maybe<IEquipmentDraftSlot> = slots.find(
      ({ picture }: IEquipmentDraftSlot) =>
        comparer.structural(picture.cells, this.picked) && isCellInRect(picture.cells, cell)
    );

    return picked ?? findEquipmentDraftSlot(slots, cell);
  }

  /**
   * @param picture - A sheet's picture with every slot where its configs lay it.
   * @returns It with the slots moved.
   */
  private toMoved(picture: IEquipmentSheetPicture): IEquipmentSheetPicture {
    const { moves } = this;
    const sprites: ReadonlyArray<EquipmentSprite> = this.editorService.sprite.value?.sprites ?? [];
    const kept: Array<Rect<number>> = sprites
      .map((sprite: EquipmentSprite) => sprite.cells)
      .filter((cells: Rect<number>) => !moves.some((move: IEquipmentSlotMove) => isSameRect(move.from, cells)));

    return toMovedPicture(picture, moves, kept);
  }

  /**
   * @param isDraftChosen - Whether to show the new sheet rather than the open one.
   */
  @BoundAction()
  public setDraftChosen(isDraftChosen: boolean): void {
    this.isDraftChosen = isDraftChosen;
  }

  /**
   * @param isCompared - Whether to show the sheet not chosen.
   */
  @BoundAction()
  public setCompared(isCompared: boolean): void {
    this.isCompared = isCompared;
  }

  /**
   * @param slot - Slot of the new sheet to look at.
   */
  @BoundAction()
  public selectSlot(slot: IEquipmentDraftSlot): void {
    this.picked = slot.picture.cells;
    this.gridService.revealCell([slot.picture.cells.y, slot.picture.cells.x]);
  }
}
