import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, Observable, RefObservable } from "@wirestate/mobx";
import { EquipmentSheetDraftMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Nullable } from "@xrf/types";

import { isCellInRect, TEquipmentCell } from "@/core/sprite-equipment/lib";
import {
  findEquipmentDraftSlot,
  IEquipmentDraftSlot,
  toEquipmentDraftSlots,
} from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** A sheet's picture and the pixels its cells span on it. */
export interface IEquipmentSheetPicture {
  image: HTMLImageElement;
  cellSize: number;
}

/**
 * Which of the open sheet and the one made anew is on screen, and which slot of them is being looked at.
 */
@Injectable()
export class EquipmentSheetViewService {
  /** Whether the new sheet is shown while there is one, rather than the open one. */
  @Observable()
  public isDraftChosen: boolean = true;

  /** Whether the sheet not chosen is shown for as long as a person holds it. */
  @Observable()
  public isCompared: boolean = false;

  /** The slot last picked from a list, which tells apart slots lying over each other. */
  @RefObservable()
  private picked: Nullable<IEquipmentDraftSlot> = null;

  public constructor(
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService)
  ) {}

  /** The open sheet's picture. */
  @Computed()
  public get current(): Nullable<IEquipmentSheetPicture> {
    const sprite: Nullable<IOpenEquipmentSprite> = this.editorService.spriteImage.value;

    return sprite && { cellSize: this.editorService.cellSize, image: sprite.image };
  }

  /** The new sheet's picture. */
  @Computed()
  public get next(): Nullable<IEquipmentSheetPicture> {
    const draft: Nullable<EquipmentSheetDraftMetadata> = this.draftService.draft;
    const image: Nullable<HTMLImageElement> = this.draftService.picture.value;

    return draft && image && { cellSize: draft.density, image };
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

  /** The slots of the new sheet. */
  @Computed()
  public get slots(): Array<IEquipmentDraftSlot> {
    return toEquipmentDraftSlots(this.draftService.draft?.pictures ?? []);
  }

  /** The slot of the new sheet under the cell being explained. */
  @Computed()
  public get selectedSlot(): Nullable<IEquipmentDraftSlot> {
    const { picked, slots } = this;
    const cell: Nullable<TEquipmentCell> = this.gridService.selectedCell;

    if (!cell) {
      return null;
    }

    return picked && slots.includes(picked) && isCellInRect(picked.picture.cells, cell)
      ? picked
      : findEquipmentDraftSlot(slots, cell);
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
    this.picked = slot;
    this.gridService.revealCell([slot.picture.cells.y, slot.picture.cells.x]);
  }
}
