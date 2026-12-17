import { CommandBus, inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { IPanelSetActiveCommand, PANEL_SET_ACTIVE_COMMAND } from "@/core/shell/panels/panel-messages";
import {
  IEquipmentLayout,
  isCellWithin,
  isSameCell,
  TEquipmentCell,
  toEquipmentLayout,
} from "@/core/sprite-equipment/lib";
import { EEquipmentPanelId } from "@/tools/sprite-equipment-editor/lib/panels/equipment-panel-id";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * The lattice over the open sheet, and which cell of it is being explained.
 */
@Injectable()
export class EquipmentGridService {
  @Observable()
  private picked: Nullable<TEquipmentCell> = null;

  /** The item last picked by itself, which tells apart those sharing a slot. */
  @Observable()
  private pickedSection: Nullable<string> = null;

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly commandBus: CommandBus = inject(CommandBus)
  ) {}

  @Computed()
  public get layout(): Nullable<IEquipmentLayout> {
    const sprite = this.editorService.spriteImage.value;

    return sprite
      ? toEquipmentLayout(sprite.image.width, sprite.image.height, this.editorService.gridSize, sprite.metadata.sprites)
      : null;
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
    const sprite: Maybe<EquipmentSprite> = this.editorService.sprite.value?.sprites.find(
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

  @BoundAction()
  public clearSelection(): void {
    this.picked = null;
    this.pickedSection = null;
  }
}
