import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction, RefObservable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, LatestFlow, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { itemsBulkRoutes } from "@xrf/ipc/commands/items-bulk";
import { ItemRequest } from "@xrf/ipc/types/xrf-editor-items";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemIconSettings } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import {
  DEFAULT_ICON_SETTINGS,
  describeIconChange,
  IIconSettings,
  restIconEdit,
  toIconRender,
  toIconSettings,
} from "@/core/icons/lib/icon-settings";
import { EquipmentDocumentService } from "@/tools/sprite-equipment-editor/services/equipment-document";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/**
 * Input of one icon drawing.
 */
interface IEquipmentIconShot {
  density: number;
  item: ItemRequest;
  render: IconRenderConfig;
}

/**
 * Service for the selected item's icon: its render settings and its picture.
 *
 * Each change is a step of the document, named after the setting and the item.
 */
@Injectable()
export class EquipmentIconService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Object URL of the last drawn icon, kept while the next one is drawn. This service revokes it. */
  @RefObservable()
  public picture: AsyncState<string> = AsyncState.idle();

  /** Whether the item is shown in the panel; nothing is read or drawn until then. */
  @Observable()
  private isShown: boolean = false;

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
    private readonly documentService: EquipmentDocumentService = inject(EquipmentDocumentService),
    private readonly draftService: EquipmentDraftService = inject(EquipmentDraftService),
    private readonly viewService: EquipmentSheetViewService = inject(EquipmentSheetViewService)
  ) {}

  /**
   * Selected item: the one picked on its own, else the one its slot of the new sheet shows, else the first in the cell.
   */
  @Computed()
  public get sprite(): Nullable<EquipmentSprite> {
    const { selectedSprite, selectedSprites } = this.gridService;
    const shown: Maybe<string> = this.viewService.selectedSlot?.section;

    return (
      selectedSprite ??
      selectedSprites.find((it: EquipmentSprite) => it.section === shown) ??
      selectedSprites.at(0) ??
      null
    );
  }

  /**
   * Selected item's icon settings from its configs, or null until they are read.
   */
  @Computed()
  public get item(): Nullable<ItemIconSettings> {
    return (this.sprite && this.documentService.document.source?.items.get(this.sprite.section)) ?? null;
  }

  /**
   * Current settings of the icon, or null until the item is read.
   */
  @Computed()
  public get settings(): Nullable<IIconSettings> {
    const render: Nullable<IconRenderConfig> = this.item && this.documentService.getRender(this.item.item.section);

    return render && toIconSettings(render);
  }

  /**
   * Settings a reset returns to, those of any item of the same kind.
   */
  @Computed()
  public get defaults(): IIconSettings {
    return this.item ? toIconSettings(this.item.standard) : DEFAULT_ICON_SETTINGS;
  }

  /**
   * Whether the item's own section has unsaved changes.
   */
  @Computed()
  public get isChanged(): boolean {
    return Boolean(this.item && this.documentService.renders.isEdited(this.item.item.section));
  }

  /**
   * Whether the item names a model.
   */
  @Computed()
  public get hasModel(): boolean {
    return Boolean(this.item?.configured.visual ?? this.item?.item.visual);
  }

  /**
   * Reason the item's configs could not be read, else the reason it could not be redrawn on the new sheet, or null.
   */
  @Computed()
  public get failure(): Nullable<string> {
    const section: Nullable<string> = this.sprite?.section ?? null;

    return section && (this.documentService.findFailure(section) ?? this.draftService.findFailure(section));
  }

  /**
   * Icon to draw, at the new sheet's density, or null while there is none.
   */
  @Computed()
  private get shot(): Nullable<IEquipmentIconShot> {
    const sheet: Nullable<EquipmentSpriteMetadata> = this.editorService.sprite.value;
    const { item } = this;
    const render: Nullable<IconRenderConfig> = item && this.documentService.getRender(item.item.section);

    return this.isShown && sheet && item && render && this.hasModel
      ? {
          density: this.draftService.density,
          item: { isDltx: sheet.open.isDltx, roots: sheet.open.roots, section: item.item.section },
          render,
        }
      : null;
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => (this.isShown ? (this.sprite?.section ?? null) : null), this.documentService.look, {
        fireImmediately: true,
      }),
      reaction(() => this.shot, this.draw, { equals: comparer.structural, fireImmediately: true }),
    ];
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.followed.forEach((stop: () => void) => stop());
    this.setPicture(AsyncState.idle());
  }

  /**
   * Sets whether the panel shows the item, which starts or stops reading and drawing.
   *
   * @param isShown - Whether it is shown.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown;
  }

  /**
   * Selects another item of the selected cell.
   *
   * @param section - Section of the item.
   */
  @BoundAction()
  public select(section: string): void {
    const sprite: Maybe<EquipmentSprite> = this.gridService.selectedSprites.find(
      (it: EquipmentSprite) => it.section === section
    );

    if (sprite) {
      this.gridService.revealSprite(sprite);
    }
  }

  /**
   * Changes some of the icon's settings.
   *
   * @param change - Settings to change; the others stay.
   */
  @BoundAction()
  public change(change: Partial<IIconSettings>): void {
    if (this.settings) {
      const next: IIconSettings = { ...this.settings, ...change };

      this.put(`Change ${describeIconChange(this.settings, next)}`, next);
    }
  }

  /**
   * Resets the icon to the settings of any item of its kind.
   */
  @BoundAction()
  public reset(): void {
    this.put("Reset icon", this.defaults);
  }

  /**
   * Discards the item's unsaved changes.
   */
  @BoundAction()
  public revert(): void {
    const { item } = this;

    if (item) {
      this.documentService.document.edit(`Discard changes of ${item.item.section}`, () =>
        this.documentService.renders.revert([item.item.section])
      );
    }
  }

  /**
   * Changes the item's render settings in a step.
   *
   * @param action - Start of the step's label, which the item's section completes: "Change yaw".
   * @param settings - New settings of the icon.
   */
  private put(action: string, settings: IIconSettings): void {
    const { item } = this;
    const render: Nullable<IconRenderConfig> = item && this.documentService.getRender(item.item.section);

    if (item && render && this.documentService.canEdit) {
      this.documentService.document.edit(`${action} of ${item.item.section}`, () =>
        this.documentService.renders.change({ [item.item.section]: toIconRender(settings, render) })
      );
    }
  }

  /**
   * Draws the icon once editing pauses; the latest request wins, and null clears the picture.
   */
  @LatestFlow()
  private *draw(shot: Nullable<IEquipmentIconShot>): TFlow {
    if (!shot) {
      this.setPicture(AsyncState.idle());

      return;
    }

    this.picture = this.picture.asLoading();

    try {
      yield* call(restIconEdit());

      const png: ArrayBuffer = yield* call(fetchBulk(itemsBulkRoutes.drawIcon(shot.item, shot.render, shot.density)));

      this.setPicture(AsyncState.ready(URL.createObjectURL(new Blob([png], { type: "image/png" }))));
    } catch (error: unknown) {
      const failure: Error = transformError(error);

      this.log.error("Failed to draw the item's icon:", failure);
      this.setPicture(AsyncState.failed(failure));
    }
  }

  /**
   * Replaces the picture and revokes the previous one.
   */
  @BoundAction()
  private setPicture(picture: AsyncState<string>): void {
    if (this.picture.value && this.picture.value !== picture.value) {
      URL.revokeObjectURL(this.picture.value);
    }

    this.picture = picture;
  }
}
