import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, flowResult, Observable, reaction, RefObservable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, LatestFlow, LeadingFlow, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { itemsCommands } from "@xrf/ipc/commands/items";
import { itemsBulkRoutes } from "@xrf/ipc/commands/items-bulk";
import { ItemRequest, SavedIconRender } from "@xrf/ipc/types/xrf-editor-items";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { IconRenderConfig, ItemIconSettings } from "@xrf/ipc/types/xrf-icon-renderer";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import {
  DEFAULT_ICON_SETTINGS,
  ICON_EDIT_REST,
  IIconSettings,
  toIconRender,
  toIconSettings,
} from "@/core/icons/lib/icon-settings";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { EquipmentDraftService } from "@/tools/sprite-equipment-editor/services/equipment-draft";
import { EquipmentGridService } from "@/tools/sprite-equipment-editor/services/equipment-grid";
import { EquipmentSheetViewService } from "@/tools/sprite-equipment-editor/services/equipment-sheet-view";
import { SpriteEquipmentEditorService } from "@/tools/sprite-equipment-editor/services/sprite-equipment-editor";

/** An item as it was read, and what it was asked for by. */
interface IReadItemIcon {
  request: ItemRequest;
  settings: ItemIconSettings;
}

/** What an icon is drawn of. */
interface IEquipmentIconShot {
  density: number;
  item: ItemRequest;
  render: IconRenderConfig;
}

/**
 * How the icon of the item picked on the sheet is drawn from its model: read from its configs, changed and looked at
 * here, and written back into them once saved. What is changed of an item is kept while others are looked at, and lost
 * once another sheet is opened.
 */
@Injectable()
export class EquipmentIconService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Reading the item picked. */
  public readonly reading: CommandOperation<IReadItemIcon> = new CommandOperation(this.log);

  /** Writing it into its configs. */
  public readonly saving: CommandOperation<SavedIconRender> = new CommandOperation(this.log);

  /** An object URL of the icon last drawn, kept while the next one is; this service's to let go. */
  @RefObservable()
  public picture: AsyncState<string> = AsyncState.idle();

  /** Whether a person looks at the item picked; nothing is read or drawn of it until then. */
  @Observable()
  private isShown: boolean = false;

  /** What is changed and not saved, by the section declaring the item. */
  @RefObservable()
  private edits: ReadonlyMap<string, IIconSettings> = new Map();

  private followed: Array<() => void> = [];

  public constructor(
    private readonly editorService: SpriteEquipmentEditorService = inject(SpriteEquipmentEditorService),
    private readonly gridService: EquipmentGridService = inject(EquipmentGridService),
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
    const read: Nullable<IReadItemIcon> = this.reading.value;

    return read && comparer.structural(read.request, this.request) ? read.settings : null;
  }

  /** How its icon is drawn here, saved or not; null until its configs are read. */
  @Computed()
  public get settings(): Nullable<IIconSettings> {
    const { item } = this;

    return item && (this.edits.get(item.item.section) ?? toIconSettings(item.configured));
  }

  /** What each of its settings goes back to: how any item of its kind is drawn. */
  @Computed()
  public get defaults(): IIconSettings {
    return this.item ? toIconSettings(this.item.standard) : DEFAULT_ICON_SETTINGS;
  }

  /** Whether it is drawn here otherwise than its configs say. */
  @Computed()
  public get isChanged(): boolean {
    return Boolean(this.item && !comparer.structural(this.settings, toIconSettings(this.item.configured)));
  }

  /** Whether it names a model to be drawn from. */
  @Computed()
  public get hasModel(): boolean {
    return Boolean(this.item?.configured.visual ?? this.item?.item.visual);
  }

  /** Who is asked for, or null while nobody looks at an item of a game folder. */
  @Computed()
  private get request(): Nullable<ItemRequest> {
    const sheet: Nullable<EquipmentSpriteMetadata> = this.editorService.sprite.value;

    return this.isShown && sheet?.canCompose && this.sprite
      ? { isDltx: sheet.open.isDltx, roots: sheet.open.roots, section: this.sprite.section }
      : null;
  }

  /** The icon to draw, as fine as the new sheet is. */
  @Computed()
  private get shot(): Nullable<IEquipmentIconShot> {
    const { item, request, settings } = this;

    return item && request && settings && this.hasModel
      ? { density: this.draftService.density, item: request, render: toIconRender(settings, item.configured) }
      : null;
  }

  @OnProvision()
  public onProvision(): void {
    this.followed = [
      reaction(() => this.request, this.read, { equals: comparer.structural, fireImmediately: true }),
      reaction(() => this.shot, this.draw, { equals: comparer.structural, fireImmediately: true }),
      reaction(() => this.editorService.sprite.value?.open ?? null, this.forgetEdits, { equals: comparer.structural }),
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
    if (this.item && this.settings) {
      this.edits = new Map(this.edits).set(this.item.item.section, { ...this.settings, ...change });
    }
  }

  /** Draws the item as any of its kind is. */
  @BoundAction()
  public reset(): void {
    this.change(this.defaults);
  }

  /** Draws the item as its configs say again. */
  @BoundAction()
  public revert(): void {
    if (this.item) {
      this.forget(this.item.item.section);
    }
  }

  /** Writes how the item is drawn into its configs, and draws it so on the new sheet where there is one. */
  @LeadingFlow("saving")
  public *save(): TFlow {
    const { item, request, settings } = this;

    if (!item || !request || !settings) {
      return;
    }

    const { section } = request;
    const completion: TCommandCompletion<SavedIconRender> = yield* this.saving.run({
      command: () => itemsCommands.saveIconRender(request, toIconRender(settings, item.configured)),
      failure: "Could not save how the icon is drawn",
      name: "Save icon render",
      subject: section,
      success: (saved: SavedIconRender) => ({
        details: `[${saved.section}] of ${saved.path}`,
        title: `Saved how ${section} is drawn`,
      }),
    });

    if (completion.error !== null) {
      return;
    }

    // Only once it is read again, or what was saved would be drawn as it was before in between. Picking another item
    // meanwhile reads that one instead.
    yield* call(flowResult(this.read(this.request)));

    if (comparer.structural(this.edits.get(section), settings)) {
      this.forget(section);
    }

    yield* call(flowResult(this.draftService.redraw(section)));
  }

  /** Forgets what is changed of one item. */
  @BoundAction()
  private forget(section: string): void {
    const edits: Map<string, IIconSettings> = new Map(this.edits);

    edits.delete(section);
    this.edits = edits;
  }

  /** Forgets what is changed of every item: another sheet is open. */
  @BoundAction()
  private forgetEdits(): void {
    this.edits = new Map();
  }

  /** Reads the item asked for, latest wins; none leaves the last one read. */
  @LatestFlow()
  private *read(request: Nullable<ItemRequest>): TFlow {
    if (!request) {
      return;
    }

    yield* this.reading.run({
      command: async () => ({ request, settings: await itemsCommands.readIcon(request) }),
      failure: "Could not read how the item's icon is drawn",
      name: "Read item icon",
      subject: request.section,
    });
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
      yield* call(new Promise<void>((resolve) => setTimeout(resolve, ICON_EDIT_REST)));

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
