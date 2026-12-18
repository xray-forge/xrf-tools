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

/** Items of a slot being dragged elsewhere: every item of it, or one leaving the rest where they lie. */
export interface IEquipmentSlotDrag {
  sections: ReadonlyArray<string>;
  /** Where it lies. */
  from: Rect<number>;
  /** Where it would go if let go now. */
  to: Rect<number>;
  /** Why it cannot go there, or null where it can. */
  refusal: Nullable<string>;
}

/** The keys a press on the sheet began with that change what it drags. */
interface IEquipmentPressKeys {
  /** Drags the item alone out of the slot it shares. */
  altKey: boolean;
}

/** A press with no key held. */
const NO_PRESS_KEYS: IEquipmentPressKeys = { altKey: false };

/**
 * The lattice over the open sheet as its slots lie in the document and as many cells as it has there, which cell of it
 * is being explained, and the items being dragged elsewhere: a slot, or one item leaving the slot it shares, alone in a
 * drag or in the nearest free cells. A drop is one step of the document, as is a grid grown or shrunk from its top
 * left; a drag let go where the items cannot lie, or cancelled, changes nothing.
 */
@Injectable()
export class EquipmentGridService {
  @Observable()
  private picked: Nullable<TEquipmentCell> = null;

  /** The item last picked by itself, which tells apart those sharing a slot. */
  @Observable()
  private pickedSection: Nullable<string> = null;

  /** The slot being dragged, or null while none is. */
  @RefObservable()
  public drag: Nullable<IEquipmentSlotDrag> = null;

  /** Where the pointer took the slot dragged, in cells from its corner. */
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

  /** Whether slots can be dragged: their items' configs can be written, and the lattice is the sheet's own cells. */
  @Computed()
  public get canMove(): boolean {
    return this.documentService.canEdit && this.editorService.gridSize === this.editorService.cellSize;
  }

  /** The whole cells of the sheet file. */
  @Computed()
  public get ownSize(): Nullable<EquipmentSheetSize> {
    const sprite: Nullable<IOpenEquipmentSprite> = this.editorService.spriteImage.value;
    const size: number = this.editorService.cellSize;

    return sprite
      ? { columns: Math.floor(sprite.image.width / size), rows: Math.floor(sprite.image.height / size) }
      : null;
  }

  /** The sheet's whole cells, which every item has to lie within: as sized here, else the file's own. */
  @Computed()
  public get sheetCells(): Nullable<Rect<number>> {
    const size: Nullable<EquipmentSheetSize> = this.documentService.size ?? this.ownSize;

    return size ? { height: size.rows, width: size.columns, x: 0, y: 0 } : null;
  }

  /**
   * The sheet's size in the open sheet's pixels: a side keeps the file's own where it has as many whole cells there, so
   * the part of a cell it ends in stays until its grid changes, as the save keeps it.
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

  /** The items in the cell being explained, in the order the configuration declares them. */
  @Computed()
  public get selectedSprites(): ReadonlyArray<EquipmentSprite> {
    const { layout, selectedCell } = this;

    return layout && selectedCell ? layout.at(selectedCell) : EMPTY_ARRAY;
  }

  /** The one of them picked by itself, or null where only their cell was. */
  @Computed()
  public get selectedSprite(): Nullable<EquipmentSprite> {
    return this.selectedSprites.find((it: EquipmentSprite) => it.section === this.pickedSection) ?? null;
  }

  /**
   * Explains a cell, or stops explaining it when it is the one already open.
   *
   * @param cell - Cell to explain, or null to explain nothing.
   */
  @BoundAction()
  public selectCell(cell: Nullable<TEquipmentCell>): void {
    this.picked = isSameCell(this.picked, cell) ? null : cell;
    this.pickedSection = null;
  }

  /**
   * Explains a cell, whichever one was open before.
   *
   * @param cell - Cell to explain.
   */
  @BoundAction()
  public revealCell(cell: TEquipmentCell): void {
    this.picked = cell;
    this.pickedSection = null;
  }

  /**
   * Explains the slot of one item, and picks the item among those sharing it.
   *
   * @param sprite - The item and its slot.
   */
  @BoundAction()
  public revealSprite(sprite: EquipmentSprite): void {
    this.picked = [sprite.cells.y, sprite.cells.x];
    this.pickedSection = sprite.section;
  }

  /**
   * Picks an item and opens the panel showing how it is drawn, as an undo or a redo that changed it does.
   *
   * @param section - The item; one lying on no slot of the sheet is not picked.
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
   * @param sections - The items it changed.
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
   * Takes the slot under a press to drag it, the item picked by itself where slots lie over each other there, else
   * the topmost; with Alt held, only that item, leaving the rest of its slot where it lies.
   *
   * @param point - Where the press is, in the open sheet's pixels.
   * @param keys - The keys held as it began.
   * @returns The drag, or null where nothing there can be dragged.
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
   * @param point - Where the pointer is, in the open sheet's pixels.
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
   * Lays the items dragged where they were let go, as one step, where they can lie there.
   *
   * @param point - Where they were let go, in the open sheet's pixels.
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
   * Lays items in other cells as one step, and explains the cells.
   *
   * @param sections - The items.
   * @param to - Where they lie from now on.
   * @param label - What the step is called.
   */
  @BoundAction()
  public place(sections: ReadonlyArray<string>, to: Rect<number>, label: string): void {
    const places: TEquipmentPlaces = Object.fromEntries(sections.map((section: string) => [section, to]));

    this.documentService.document.step(label, () => this.documentService.places.change(places));
    this.revealCell([to.y, to.x]);
  }

  /**
   * Grows or shrinks the sheet's grid from its top left as one step, where every item still lies on it; back to the
   * file's own cells, the edit goes.
   *
   * @param size - The whole cells it has from now on.
   */
  @BoundAction()
  public resize(size: EquipmentSheetSize): void {
    const { ownSize } = this;
    const { grid } = this.documentService;

    if (!ownSize || !this.canMove || this.findResizeRefusal(size) !== null) {
      return;
    }

    this.documentService.document.step(`Resize the sheet to ${size.columns} x ${size.rows} cells`, () =>
      size.columns === ownSize.columns && size.rows === ownSize.rows ? grid.revert(["size"]) : grid.change({ size })
    );
  }

  /**
   * @param size - Whole cells the sheet would have.
   * @returns Why it cannot have them, or null where it can.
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
   * @param sections - The items moved, of one slot.
   * @param to - Where they would lie.
   * @returns Why they cannot lie there, or null where they can.
   */
  private findRefusal(sections: ReadonlyArray<string>, to: Rect<number>): Nullable<string> {
    const { sheetCells } = this;
    const { document, sprites } = this.documentService;

    return sheetCells && document.source
      ? findSlotRefusal(sprites, document.source.places, sections, to, sheetCells.width, sheetCells.height)
      : "It would lie off the sheet";
  }
}
