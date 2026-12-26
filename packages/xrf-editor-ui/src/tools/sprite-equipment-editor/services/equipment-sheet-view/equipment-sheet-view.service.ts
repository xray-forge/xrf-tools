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
 * Service that decides which sheet is shown, the open or the new one, and which of its slots is selected.
 *
 * Both pictures show the items at their current cells, and dragged ones at the drag's target.
 */
@Injectable()
export class EquipmentSheetViewService {
  /** Whether the user chose the new sheet over the open one; it applies while there is a new sheet. */
  @Observable()
  public isDraftChosen: boolean = true;

  /** Whether the other sheet is shown instead, while the user holds the compare button. */
  @Observable()
  public isCompared: boolean = false;

  /** Cells of the slot last selected in the list, which tell it apart from slots that overlap it. */
  @RefObservable()
  private picked: Nullable<Rect<number>> = null;

  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService),
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly pictureService: EquipmentPictureService = inject(EquipmentPictureService)
  ) {}

  /**
   * Picture of the open sheet, or null while none is open.
   */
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

  /**
   * Picture of the new sheet, or null while there is none.
   */
  @Computed()
  public get next(): Nullable<IEquipmentSheetPicture> {
    const picture: Nullable<IEquipmentSheetPicture> = this.draftService.draft && this.draftService.picture.value;

    return picture && this.toPasted(toPlacedPicture(picture, this.draftService.laid, this.placed));
  }

  /**
   * Adds the pasted pictures on top of a sheet's picture.
   *
   * @param picture - Picture with the items already at their current cells.
   * @returns The picture with a layer for each paste.
   */
  private toPasted(picture: IEquipmentSheetPicture): IEquipmentSheetPicture {
    const pasted: Array<IEquipmentSheetLayer> = this.pictureService.listLayers(this.placed);

    return pasted.length > 0 ? { ...picture, layers: [...picture.layers, ...pasted] } : picture;
  }

  /**
   * Every item of the open sheet at its current cells, with dragged ones at the drag's target.
   */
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

  /**
   * Whether the new sheet is on screen.
   */
  @Computed()
  public get isDraftShown(): boolean {
    return this.next !== null && this.isDraftChosen !== this.isCompared;
  }

  /**
   * Picture on screen.
   */
  @Computed()
  public get shown(): Nullable<IEquipmentSheetPicture> {
    return this.isDraftShown ? this.next : this.current;
  }

  /**
   * Slots of the new sheet at their current cells.
   *
   * A slot moves when all its items move to the same cells. One that only some items left stays until the sheet is
   * redrawn.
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

  /**
   * Slot of the new sheet at the selected cell: the one selected in the list, else the topmost.
   */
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
   * Chooses the sheet to show.
   *
   * @param isDraftChosen - Whether to show the new sheet instead of the open one.
   */
  @BoundAction()
  public setDraftChosen(isDraftChosen: boolean): void {
    this.isDraftChosen = isDraftChosen;
  }

  /**
   * Shows the other sheet while the user compares them.
   *
   * @param isCompared - Whether to show the sheet that is not chosen.
   */
  @BoundAction()
  public setCompared(isCompared: boolean): void {
    this.isCompared = isCompared;
  }

  /**
   * Selects a slot of the new sheet and its top left cell.
   *
   * @param slot - Slot to select.
   */
  @BoundAction()
  public selectSlot(slot: IEquipmentDraftSlot): void {
    this.picked = slot.picture.cells;
    this.gridService.revealCell([slot.picture.cells.y, slot.picture.cells.x]);
  }
}
