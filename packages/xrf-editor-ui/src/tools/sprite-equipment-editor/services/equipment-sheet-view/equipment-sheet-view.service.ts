import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, RefObservable } from "@wirestate/mobx";
import { EquipmentDraftEntry } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import {
  IEquipmentSheetLayer,
  IEquipmentSheetPicture,
  isCellInRect,
  isSameRect,
  TEquipmentCell,
  toPlacedPicture,
} from "@/core/sprite-equipment/lib";
import {
  findEquipmentDraftSlot,
  IEquipmentDraftSlot,
  toEquipmentDraftSlots,
} from "@/tools/sprite-equipment-editor/lib/draft";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService, IEquipmentSlotDrag } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentPictureService } from "@/tools/sprite-equipment-editor/services/equipment-picture";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Which of the open sheet and the one made anew is on screen, with each item where the document lays it and those
 * dragged where they would go, and which slot of them is being looked at.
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
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly pictureService: EquipmentPictureService = inject(EquipmentPictureService)
  ) {}

  /** The open sheet's picture. */
  @Computed()
  public get current(): Nullable<IEquipmentSheetPicture> {
    const sprite: Nullable<IOpenEquipmentSprite> = this.editorService.spriteImage.value;
    const picture: Nullable<IEquipmentSheetPicture> = sprite && {
      cellSize: this.editorService.cellSize,
      holes: [],
      image: sprite.image,
      layers: [],
    };

    return (
      picture && this.toPasted(toPlacedPicture(picture, this.editorService.sprite.value?.sprites ?? [], this.placed))
    );
  }

  /** The new sheet's picture. */
  @Computed()
  public get next(): Nullable<IEquipmentSheetPicture> {
    const picture: Nullable<IEquipmentSheetPicture> = this.draftService.draft && this.draftService.picture.value;

    return picture && this.toPasted(toPlacedPicture(picture, this.draftService.laid, this.placed));
  }

  /**
   * @param picture - A sheet's picture, its items where they are to lie.
   * @returns It with the pictures pasted over its slots on top, wherever their items lie.
   */
  private toPasted(picture: IEquipmentSheetPicture): IEquipmentSheetPicture {
    const pasted: Array<IEquipmentSheetLayer> = this.pictureService.listLayers(this.placed);

    return pasted.length > 0 ? { ...picture, layers: [...picture.layers, ...pasted] } : picture;
  }

  /** Every item of the open sheet where the document lays it, and those dragged where they would go. */
  @Computed()
  private get placed(): ReadonlyArray<EquipmentSprite> {
    const drag: Nullable<IEquipmentSlotDrag> = this.gridService.drag;
    const { sprites } = this.documentService;

    return drag
      ? sprites.map((sprite: EquipmentSprite) =>
          drag.sections.includes(sprite.section) ? { ...sprite, cells: drag.to } : sprite
        )
      : sprites;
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

  /**
   * The slots of the new sheet, where the document lays them: one whose items all lie elsewhere together goes with
   * them, and one some of them leave stays until the new sheet is drawn again.
   */
  @Computed()
  public get slots(): Array<IEquipmentDraftSlot> {
    const { sprites } = this.documentService;
    const entries: ReadonlyArray<EquipmentDraftEntry> = this.draftService.draft?.entries ?? [];

    return toEquipmentDraftSlots(
      entries.map((entry: EquipmentDraftEntry) => {
        const places: Array<Rect<number>> = sprites
          .filter((sprite: EquipmentSprite) => entry.picture.sections.includes(sprite.section))
          .map((sprite: EquipmentSprite) => sprite.cells);
        const [place] = places;

        return place && places.every((cells: Rect<number>) => isSameRect(cells, place))
          ? { ...entry, picture: { ...entry.picture, cells: place } }
          : entry;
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
