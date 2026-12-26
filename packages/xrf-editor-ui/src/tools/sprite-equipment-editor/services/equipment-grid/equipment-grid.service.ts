import { CommandBus, inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, Observable, RefObservable } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSheetSize, EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { IPanZoomPoint, IPanZoomSize } from "@xrf/math";
import { Maybe, Nullable } from "@xrf/types";
import { IImageViewportDrag } from "@xrf/ui/media/image-viewport";

import { IPanelSetActiveCommand, PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import {
  findSheetSizeRefusal,
  findSlotRefusal,
  IEquipmentLayout,
  isCellWithin,
  isSameCell,
  isSameRect,
  TEquipmentCell,
  toCellAt,
  toEquipmentLayout,
} from "@/core/sprite-equipment/lib";
import { EEquipmentPanelId } from "@/tools/sprite-equipment-editor/lib/panels/equipment-panel-id";
import {
  EquipmentDocumentService,
  TEquipmentPlaces,
} from "@/tools/sprite-equipment-editor/services/equipment-document";
import {
  IOpenEquipmentSprite,
  SpriteEquipmentEditorService,
} from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Drag of a slot's items to other cells: all of them, or one that leaves the rest in place.
 */
export interface IEquipmentSlotDrag {
  sections: ReadonlyArray<string>;
  /** Cells the drag started from. */
  from: Rect<number>;
  /** Current target cells. */
  to: Rect<number>;
  /** Reason the items cannot be placed at the target, or null when they can. */
  refusal: Nullable<string>;
}

/**
 * Modifier keys held when a press on the sheet began.
 */
interface IEquipmentPressKeys {
  /** Whether to drag one item out of its shared slot instead of the whole slot. */
  altKey: boolean;
}

/**
 * Press without modifier keys.
 */
const NO_PRESS_KEYS: IEquipmentPressKeys = { altKey: false };

/**
 * Service for the lattice over the open sheet: its layout with the unsaved edits, the selected cell and item, moving
 * slots and resizing the grid.
 *
 * A drop and a resize are each one step of the document. A cancelled drag, or a drop where the items cannot be placed,
 * changes nothing.
 */
@Injectable()
export class EquipmentGridService {
  @Observable()
  private picked: Nullable<TEquipmentCell> = null;

  /** Item picked on its own, which tells it apart from the others in its slot. */
  @Observable()
  private pickedSection: Nullable<string> = null;

  /** Drag in progress, or null. */
  @RefObservable()
  public drag: Nullable<IEquipmentSlotDrag> = null;

  /** Offset of the pressed cell from the dragged slot's top left, in cells. */
  private grab: IPanZoomPoint = { x: 0, y: 0 };

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly commandBus: CommandBus = inject(CommandBus)
  ) {}

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      this.documentService.renders.onReveal(this.revealFirst),
      this.documentService.places.onReveal(this.revealFirst),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
  }

  @Computed()
  public get layout(): Nullable<IEquipmentLayout> {
    const { sheetPixels } = this;

    return sheetPixels
      ? toEquipmentLayout(
          sheetPixels.width,
          sheetPixels.height,
          this.editorService.gridSize,
          this.documentService.sprites
        )
      : null;
  }

  /**
   * Whether slots can be moved: the items can be edited, and the lattice uses the sheet's own cell size.
   */
  @Computed()
  public get canMove(): boolean {
    return this.documentService.canEdit && this.editorService.gridSize === this.editorService.cellSize;
  }

  /**
   * Size of the sheet file in whole cells.
   */
  @Computed()
  public get ownSize(): Nullable<EquipmentSheetSize> {
    return this.editorService.sprite.value?.size ?? null;
  }

  /**
   * Whole cells of the sheet at its current size, which every item has to stay within.
   */
  @Computed()
  public get sheetCells(): Nullable<Rect<number>> {
    const size: Nullable<EquipmentSheetSize> = this.documentService.size ?? this.ownSize;

    return size ? { height: size.rows, width: size.columns, x: 0, y: 0 } : null;
  }

  /**
   * Current size of the sheet in the open sheet's pixels.
   *
   * A side with an unchanged number of cells keeps the file's exact size, including a partial last cell, as a save
   * does.
   */
  @Computed()
  public get sheetPixels(): Nullable<IPanZoomSize> {
    const sprite: Nullable<IOpenEquipmentSprite> = this.editorService.spriteImage.value;
    const { ownSize, sheetCells } = this;
    const size: number = this.editorService.cellSize;

    if (!sprite || !ownSize || !sheetCells) {
      return null;
    }

    return {
      height: sheetCells.height === ownSize.rows ? sprite.image.height : sheetCells.height * size,
      width: sheetCells.width === ownSize.columns ? sprite.image.width : sheetCells.width * size,
    };
  }

  @Computed()
  public get selectedCell(): Nullable<TEquipmentCell> {
    const layout: Nullable<IEquipmentLayout> = this.layout;

    return layout && this.picked && isCellWithin(layout.grid, this.picked) ? this.picked : null;
  }

  /**
   * Items in the selected cell, in declaration order.
   */
  @Computed()
  public get selectedSprites(): ReadonlyArray<EquipmentSprite> {
    const { layout, selectedCell } = this;

    return layout && selectedCell ? layout.at(selectedCell) : EMPTY_ARRAY;
  }

  /**
   * Selected item that was picked on its own, or null when only its cell was.
   */
  @Computed()
  public get selectedSprite(): Nullable<EquipmentSprite> {
    return this.selectedSprites.find((it: EquipmentSprite) => it.section === this.pickedSection) ?? null;
  }

  /**
   * Selects a cell, or clears the selection when it is already selected.
   *
   * @param cell - Cell as `[row, column]`, or null to clear the selection.
   */
  @BoundAction()
  public selectCell(cell: Nullable<TEquipmentCell>): void {
    this.picked = isSameCell(this.picked, cell) ? null : cell;
    this.pickedSection = null;
  }

  /**
   * Selects a cell, also when it is already selected.
   *
   * @param cell - Cell as `[row, column]`.
   */
  @BoundAction()
  public revealCell(cell: TEquipmentCell): void {
    this.picked = cell;
    this.pickedSection = null;
  }

  /**
   * Selects an item's slot and picks the item in it.
   *
   * @param sprite - Sprite of the item.
   */
  @BoundAction()
  public revealSprite(sprite: EquipmentSprite): void {
    this.picked = [sprite.cells.y, sprite.cells.x];
    this.pickedSection = sprite.section;
  }

  /**
   * Picks an item and opens the Icon panel.
   *
   * @param section - Section of the item; ignored when it is not on the sheet.
   */
  @BoundAction()
  public revealItem(section: string): void {
    const sprite: Maybe<EquipmentSprite> = this.documentService.sprites.find(
      (it: EquipmentSprite) => it.section === section
    );

    if (sprite) {
      this.revealSprite(sprite);
      this.commandBus.execute<void, IPanelSetActiveCommand>(
        PANEL_SET_ACTIVE_COMMAND,
        { panelId: EEquipmentPanelId.ICON, side: "right" },
        { optional: true }
      );
    }
  }

  /**
   * Shows the first item an undo or a redo changed.
   *
   * @param sections - Changed items.
   */
  @BoundAction()
  private revealFirst(sections: ReadonlyArray<string>): void {
    const section: Maybe<string> = sections[0];

    if (section !== undefined) {
      this.revealItem(section);
    }
  }

  @BoundAction()
  public clearSelection(): void {
    this.picked = null;
    this.pickedSection = null;
  }

  /**
   * Starts a drag of the slot under a press. Where slots overlap, it takes the picked item's slot, else the topmost.
   *
   * @param point - Position of the press in the open sheet's pixels.
   * @param keys - Modifier keys held; with Alt only the item is dragged, not its whole slot.
   * @returns The drag's handlers, or null when nothing there can be dragged.
   */
  @BoundAction()
  public press(point: IPanZoomPoint, keys: IEquipmentPressKeys = NO_PRESS_KEYS): Nullable<IImageViewportDrag> {
    const { layout } = this;
    const cell: Nullable<TEquipmentCell> = layout && this.canMove ? toCellAt(layout.grid, point.x, point.y) : null;
    const under: ReadonlyArray<EquipmentSprite> = layout && cell ? layout.at(cell) : EMPTY_ARRAY;
    const taken: Maybe<EquipmentSprite> =
      under.find((it: EquipmentSprite) => it.section === this.pickedSection) ?? under[under.length - 1];

    if (!layout || !cell || !taken) {
      return null;
    }

    const from: Rect<number> = taken.cells;

    this.grab = { x: cell[1] - from.x, y: cell[0] - from.y };
    this.drag = {
      from,
      refusal: null,
      sections: keys.altKey
        ? [taken.section]
        : layout.sprites
            .filter((sprite: EquipmentSprite) => isSameRect(sprite.cells, from))
            .map((sprite: EquipmentSprite) => sprite.section),
      to: from,
    };

    return { cancel: this.cancelDrag, end: this.drop, move: this.dragTo };
  }

  /**
   * Moves the drag's target to the pointer.
   *
   * @param point - Pointer position in the open sheet's pixels.
   */
  @BoundAction()
  private dragTo(point: IPanZoomPoint): void {
    const { drag } = this;
    const size: number = this.editorService.cellSize;

    if (!drag) {
      return;
    }

    const to: Rect<number> = {
      ...drag.from,
      x: Math.floor(point.x / size) - this.grab.x,
      y: Math.floor(point.y / size) - this.grab.y,
    };

    if (!isSameRect(to, drag.to)) {
      this.drag = { ...drag, refusal: this.findRefusal(drag.sections, to), to };
    }
  }

  /**
   * Ends the drag and moves the items, unless they cannot be placed there.
   *
   * @param point - Position of the drop in the open sheet's pixels.
   */
  @BoundAction()
  private drop(point: IPanZoomPoint): void {
    this.dragTo(point);

    const { drag } = this;

    this.drag = null;

    if (drag && !drag.refusal && !isSameRect(drag.to, drag.from)) {
      this.place(drag.sections, drag.to, `Move ${drag.sections.join(", ")}`);
    }
  }

  /**
   * Moves items to other cells as one step, and selects their new slot.
   *
   * @param sections - Items to move.
   * @param to - Target cells.
   * @param label - Label of the step.
   */
  @BoundAction()
  public place(sections: ReadonlyArray<string>, to: Rect<number>, label: string): void {
    const places: TEquipmentPlaces = Object.fromEntries(sections.map((section: string) => [section, to]));

    this.documentService.document.step(label, () => this.documentService.places.change(places));
    this.revealCell([to.y, to.x]);
  }

  /**
   * Resizes the sheet's grid from its top left as one step; does nothing when an item would lose its cells.
   *
   * @param size - New size in whole cells.
   */
  @BoundAction()
  public resize(size: EquipmentSheetSize): void {
    if (!this.canMove || this.findResizeRefusal(size) !== null) {
      return;
    }

    this.documentService.document.step(`Resize the sheet to ${size.columns} x ${size.rows} cells`, () =>
      this.documentService.grid.change({ size })
    );
  }

  /**
   * Finds why the sheet cannot be resized.
   *
   * @param size - New size in whole cells.
   * @returns The reason, or null when it can be resized.
   */
  public findResizeRefusal(size: EquipmentSheetSize): Nullable<string> {
    const { sheetCells } = this;

    return sheetCells
      ? findSheetSizeRefusal(this.documentService.sprites, { columns: sheetCells.width, rows: sheetCells.height }, size)
      : "No sheet is open";
  }

  @BoundAction()
  private cancelDrag(): void {
    this.drag = null;
  }

  /**
   * Finds why items cannot be placed somewhere.
   *
   * @param sections - Moved items, all from one slot.
   * @param to - Target cells.
   * @returns The reason, or null when they can be placed there.
   */
  private findRefusal(sections: ReadonlyArray<string>, to: Rect<number>): Nullable<string> {
    const { sheetCells } = this;
    const { document, sprites } = this.documentService;

    return sheetCells && document.source
      ? findSlotRefusal(sprites, document.source.places, sections, to, sheetCells.width, sheetCells.height)
      : "It would lie off the sheet";
  }
}
