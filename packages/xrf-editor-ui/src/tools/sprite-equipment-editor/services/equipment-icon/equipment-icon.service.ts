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

/** What an icon is drawn of. */
interface IEquipmentIconShot {
  density: number;
  item: ItemRequest;
  render: IconRenderConfig;
}

/**
 * The item picked on the sheet, how its icon is drawn as the document says, and the picture of it. A change made here
 * is a step of the document, named after the item and the setting.
 */
@Injectable()
export class EquipmentIconService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** An object URL of the icon last drawn, kept while the next one is; this service's to let go. */
  @RefObservable()
  public picture: AsyncState<string> = AsyncState.idle();

  /** Whether a person looks at the item picked; nothing is read or drawn of it until then. */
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

  /** The item picked: the one picked by itself, else the one its slot of the new sheet shows, else the first in it. */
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

  /** It as its configs describe it, or null until they are read. */
  @Computed()
  public get item(): Nullable<ItemIconSettings> {
    return (this.sprite && this.documentService.document.source?.items.get(this.sprite.section)) ?? null;
  }

  /** How its icon is drawn here, saved or not; null until its configs are read. */
  @Computed()
  public get settings(): Nullable<IIconSettings> {
    const render: Nullable<IconRenderConfig> = this.item && this.documentService.getRender(this.item.item.section);

    return render && toIconSettings(render);
  }

  /** What each of its settings goes back to: how any item of its kind is drawn. */
  @Computed()
  public get defaults(): IIconSettings {
    return this.item ? toIconSettings(this.item.standard) : DEFAULT_ICON_SETTINGS;
  }

  /** Whether its own section is changed and not saved. */
  @Computed()
  public get isChanged(): boolean {
    return Boolean(this.item && this.documentService.renders.isEdited(this.item.item.section));
  }

  /** Whether it names a model to be drawn from. */
  @Computed()
  public get hasModel(): boolean {
    return Boolean(this.item?.configured.visual ?? this.item?.item.visual);
  }

  /** Why its configs could not be read, else why the new sheet could not draw it again, or null. */
  @Computed()
  public get failure(): Nullable<string> {
    const section: Nullable<string> = this.sprite?.section ?? null;

    return section && (this.documentService.findFailure(section) ?? this.draftService.findFailure(section));
  }

  /** The icon to draw, as fine as the new sheet is. */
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
   * @param isShown - Whether a person looks at the item picked from now on.
   */
  @BoundAction()
  public setShown(isShown: boolean): void {
    this.isShown = isShown;
  }

  /**
   * @param section - The item to look at of those sharing the slot picked.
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
   * @param change - What changes of how the item's icon is drawn, the rest staying as it is.
   */
  @BoundAction()
  public change(change: Partial<IIconSettings>): void {
    if (this.settings) {
      const next: IIconSettings = { ...this.settings, ...change };

      this.put(`Change ${describeIconChange(this.settings, next)}`, next);
    }
  }

  /** Draws the item as any of its kind is. */
  @BoundAction()
  public reset(): void {
    this.put("Reset icon", this.defaults);
  }

  /** Draws the item as its configs say again. */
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
   * Draws the item otherwise, as one step of the document.
   *
   * @param action - What the step does, which the item is named after: "Change yaw".
   * @param settings - How the item is to be drawn.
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

  /** Draws the icon once its edit rests, latest wins; none to draw lets the last one go. */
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

  /** Shows a picture in place of the last, which is let go. */
  @BoundAction()
  private setPicture(picture: AsyncState<string>): void {
    if (this.picture.value && this.picture.value !== picture.value) {
      URL.revokeObjectURL(this.picture.value);
    }

    this.picture = picture;
  }
}
