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
 * The slot the item picked on the sheet shares with others: which of them a person picked for a new sheet to show there,
 * one most of them look like where none is, and the nearest free cells the item could have alone. A pick and a slot of
 * its own are each a step of the document, named after the item.
 */
@Injectable()
export class EquipmentSlotService {
  public constructor(
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly iconService: EquipmentIconService = inject(EquipmentIconService)
  ) {}

  /** Every item in the picked one's slot where the document lays it, in the order the configs declare them; none alone. */
  @Computed()
  public get items(): ReadonlyArray<EquipmentSprite> {
    const sprite: Nullable<EquipmentSprite> = this.iconService.sprite;
    const items: ReadonlyArray<EquipmentSprite> = sprite
      ? this.documentService.sprites.filter((it: EquipmentSprite) => isSameRect(it.cells, sprite.cells))
      : EMPTY_ARRAY;

    return items.length > 1 ? items : EMPTY_ARRAY;
  }

  /** The item of them a person picked to be shown, or null where they choose. */
  @Computed()
  public get picked(): Nullable<string> {
    return this.items.find((it: EquipmentSprite) => this.documentService.picks.get(it.section))?.section ?? null;
  }

  /** The cells nearest to the picked item that it could have alone, or null where it shares none or none are free. */
  @Computed()
  public get ownPlace(): Nullable<Rect<number>> {
    const sprite: Nullable<EquipmentSprite> = this.iconService.sprite;
    const sheet: Nullable<Rect<number>> = this.gridService.sheetCells;

    return sprite && sheet && this.items.length > 0 && this.gridService.canMove
      ? findFreeSlotPlace(this.documentService.sprites, [sprite.section], sprite.cells, sheet.width, sheet.height)
      : null;
  }

  /** Lays the picked item alone in the nearest cells free for it, out of the slot it shares, as one step. */
  @BoundAction()
  public giveOwnSlot(): void {
    const { ownPlace } = this;
    const section: Maybe<string> = this.iconService.sprite?.section;

    if (ownPlace && section) {
      this.gridService.place([section], ownPlace, `Give ${section} its own slot`);
    }
  }

  /**
   * Picks the item the new sheet shows in the slot, as one step; none lets its items choose again.
   *
   * @param section - One of its items, or null for none.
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
