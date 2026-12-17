import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, RefObservable, runInAction } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { call, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import { spriteEquipmentBulkRoutes } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { EEquipmentSheetSource, EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { SYSTEM_LTX_LOGICAL_PATH } from "@xrf/ipc/types/xrf-ltx";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { INVENTORY_ICON_SHEET_REFERENCE } from "@xrf/ipc/types/xrf-sprite";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { WeaponAddons } from "@xrf/ipc/types/xrf-weapon";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { describeRoots } from "@/core/assets/lib/roots";
import { urlToImage } from "@/core/assets/lib/url-to-image";
import { AssetService } from "@/core/assets/services";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { describeEquipmentSheet } from "@/core/sprite-equipment/lib";
import { toVisualIconSettings } from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import {
  IVisualAddon,
  listVisualAddons,
  selectBareBones,
  selectFittedBones,
} from "@/tools/visuals-explorer/lib/items/visual-addons";
import { IVisualItem, listVisualItems } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

/** What the sheet's picture is held under, so the next one displaces it. */
const SHEET_PICTURE_KEY: string = "visual-items-sheet";

/**
 * The items the browsed roots' configs declare, with the inventory sheet their icons are on, and opening one as the
 * icon it is to have.
 */
@Injectable()
export class VisualItemsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The inventory sheet of the browsed roots, and every section their configs place on it. */
  public readonly sheet: SessionRootResource<EquipmentSpriteMetadata> = new SessionRootResource(this.log, {
    adopted: (snapshot: SessionSnapshot<EquipmentSpriteMetadata>) => this.readPicture(snapshot),
    close: spriteEquipmentCommands.closeSprite,
    isLetGoOnFailure: true,
    subject: "inventory sheet",
  });

  /** The sheet as a picture, or none until it is read. */
  @RefObservable()
  public picture: Nullable<HTMLImageElement> = null;

  /** The browsing the sheet was read for, so the panel coming back on screen reads nothing again. */
  @RefObservable()
  private readFor: Nullable<SessionId> = null;

  /** The item last opened, its model open or not. */
  @RefObservable()
  private opened: Nullable<IVisualItem> = null;

  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  public constructor(
    private readonly assetService: AssetService = inject(AssetService),
    private readonly browseService: VisualsBrowseService = inject(VisualsBrowseService),
    private readonly visualsService: VisualsService = inject(VisualsService),
    private readonly iconService: VisualIconService = inject(VisualIconService)
  ) {}

  /** Every item naming a model, or none while the configs of what is browsed are not read. */
  @Computed()
  public get items(): ReadonlyArray<IVisualItem> {
    return this.sheet.value && !this.sheet.isLoading && this.readFor === this.browseService.roots.sessionId
      ? listVisualItems(this.sheet.value.sprites, this.browseService.visuals.value ?? EMPTY_ARRAY)
      : EMPTY_ARRAY;
  }

  /** The item whose model is on screen, or none for one opened as a model. */
  @Computed()
  public get item(): Nullable<IVisualItem> {
    const source: Maybe<AssetSource> = this.visualsService.selected?.source;

    return source?.kind === EAssetSource.ASSET && source.logicalPath === this.opened?.visual ? this.opened : null;
  }

  /** The addons the item on screen can be shown with, none for one that is no weapon. */
  @Computed()
  public get addons(): ReadonlyArray<IVisualAddon> {
    const addons: Maybe<WeaponAddons> = this.item?.sprite.addons;

    return addons ? listVisualAddons(addons, this.visualsService.bones, this.visualsService.hiddenBones) : EMPTY_ARRAY;
  }

  /** Reads the items of what is browsed, unless they are read already; one that failed is read again. */
  @BoundAction()
  public async read(): Promise<void> {
    const browsed: Nullable<SessionSnapshot<XrayRoots>> = this.browseService.roots.snapshot;

    if (!browsed || this.readFor === browsed.sessionId) {
      return;
    }

    this.readFor = browsed.sessionId;
    this.picture = null;

    const isRead: boolean = await flowResult(
      this.sheet.open(describeRoots(browsed.value), (sessionId: SessionId) =>
        spriteEquipmentCommands.openSprite({
          config: { kind: EAssetSource.ASSET, logicalPath: SYSTEM_LTX_LOGICAL_PATH },
          isDltx: false,
          roots: browsed.value,
          sessionId,
          sheet: { kind: EEquipmentSheetSource.ASSET, reference: INVENTORY_ICON_SHEET_REFERENCE },
        })
      )
    );

    // Let it be asked for again, unless another has been since.
    if (!isRead && this.readFor === browsed.sessionId) {
      runInAction(() => {
        this.readFor = null;
      });
    }
  }

  /**
   * Opens an item's model as its icon, in the cells the configs give it, a weapon with nothing attached.
   *
   * @param item - Item to open.
   */
  @BoundAction()
  public async open(item: IVisualItem): Promise<void> {
    const { addons } = item.sprite;

    this.opened = item;

    await this.visualsService.openAsset(
      item.visual,
      this.browseService.rootPaths,
      addons ? selectBareBones(addons) : undefined
    );

    // One that failed, or that another model has taken the place of, leaves the icon as it was.
    if (this.item === item) {
      const { h: rows, w: columns } = item.sprite;

      this.iconService.setSettings(toVisualIconSettings({ ...this.iconService.settings, columns, rows }));
      this.iconService.setShown(true);
    }
  }

  /**
   * Fits an addon to the weapon on screen, or takes it off.
   *
   * @param addon - Addon of it.
   * @param isFitted - Whether the weapon is to have it.
   */
  @BoundAction()
  public setAddonFitted(addon: IVisualAddon, isFitted: boolean): void {
    this.visualsService.setHiddenBones(selectFittedBones(this.visualsService.hiddenBones, addon.slot, isFitted));
  }

  /** Reads the sheet's picture, in the flow that adopted it, so a newer sheet cancels it. */
  private *readPicture(snapshot: SessionSnapshot<EquipmentSpriteMetadata>): TFlow {
    const completion: TCommandCompletion<ArrayBuffer> = yield* this.reporter.run({
      command: () => fetchBulk(spriteEquipmentBulkRoutes.readPreview(snapshot.sessionId)),
      failure: "Could not read the inventory sheet's picture",
      name: "Read inventory sheet picture",
      subject: describeEquipmentSheet(snapshot.value.open.sheet),
    });

    if (completion.error === null) {
      const url: string = this.assetService.swap(
        SHEET_PICTURE_KEY,
        new Blob([completion.result], { type: "image/png" })
      );

      this.picture = yield* call(urlToImage(url));
    }
  }
}
