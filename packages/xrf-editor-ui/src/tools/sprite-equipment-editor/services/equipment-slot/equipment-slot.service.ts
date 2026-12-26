import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

import { findFreeSlotPlace, isSameRect } from "@/core/sprite-equipment/lib";
import { EquipmentDocumentService, TEquipmentPicks } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentIconService } from "@/tools/sprite-equipment-editor/services/equipment-icon";

/**
 * Service for the slot the selected item shares with others: which item a new sheet shows there, and moving one out of
 * it.
 *
 * Without a pick the new sheet shows an item with the look most of them share. A pick and a move are each one step of
 * the document.
 */
@Injectable()
export class EquipmentSlotService {
  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly iconService: EquipmentIconService = inject(EquipmentIconService)
  ) {}

  /**
   * Items that share the selected item's slot, itself included, in declaration order; empty when it shares none.
   */
  @Computed()
  public get items(): ReadonlyArray<EquipmentSprite> {
    const sprite: Nullable<EquipmentSprite> = this.iconService.sprite;
    const items: ReadonlyArray<EquipmentSprite> = sprite
      ? this.documentService.sprites.filter((it: EquipmentSprite) => isSameRect(it.cells, sprite.cells))
      : EMPTY_ARRAY;

    return items.length > 1 ? items : EMPTY_ARRAY;
  }

  /**
   * Item the user picked to be shown, or null when none is picked.
   */
  @Computed()
  public get picked(): Nullable<string> {
    return this.items.find((it: EquipmentSprite) => this.documentService.picks.get(it.section))?.section ?? null;
  }

  /**
   * Nearest free cells for the selected item alone, or null when it shares no slot, cannot be moved or no cells are
   * free.
   */
  @Computed()
  public get ownPlace(): Nullable<Rect<number>> {
    const sprite: Nullable<EquipmentSprite> = this.iconService.sprite;
    const sheet: Nullable<Rect<number>> = this.gridService.sheetCells;

    return sprite && sheet && this.items.length > 0 && this.gridService.canMove
      ? findFreeSlotPlace(this.documentService.sprites, [sprite.section], sprite.cells, sheet.width, sheet.height)
      : null;
  }

  /**
   * Moves the selected item out of its shared slot to the nearest free cells, as one step.
   */
  @BoundAction()
  public giveOwnSlot(): void {
    const { ownPlace } = this;
    const section: Maybe<string> = this.iconService.sprite?.section;

    if (ownPlace && section) {
      this.gridService.place([section], ownPlace, `Give ${section} its own slot`);
    }
  }

  /**
   * Picks the item the new sheet shows in the slot, as one step.
   *
   * @param section - Section of the item, or null to clear the pick.
   */
  @BoundAction()
  public pick(section: Nullable<string>): void {
    const { items, picked } = this;

    if (section === picked || items.length === 0) {
      return;
    }

    const picks: TEquipmentPicks = Object.fromEntries(
      items.map((it: EquipmentSprite) => [it.section, it.section === section])
    );

    this.documentService.document.step(
      section ? `Show ${section} in its slot` : `Let the slot of ${picked} choose what it shows`,
      () => this.documentService.picks.change(picks)
    );
  }
}
