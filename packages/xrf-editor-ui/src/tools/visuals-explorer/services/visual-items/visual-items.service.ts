import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, flowResult, RefObservable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { EMPTY_ARRAY } from "@xrf/collections";
import { LatestFlow, TFlow } from "@xrf/flow";
import { itemsCommands } from "@xrf/ipc/commands/items";
import { visualsCommands } from "@xrf/ipc/commands/visuals";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { IconRenderConfig } from "@xrf/ipc/types/xrf-icon-renderer";
import { EItemIconRender, ItemList } from "@xrf/ipc/types/xrf-item";
import { RenderObjectLook } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { WeaponAddons } from "@xrf/ipc/types/xrf-weapon";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { describeRoots } from "@/core/assets/lib/roots";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { CommandReporter, TCommandCompletion } from "@/core/operations/lib/command-reporter";
import {
  getDefaultVisualIconSettings,
  IVisualIconSettings,
  toVisualIconSettings,
} from "@/tools/visuals-explorer/lib/icon/visual-icon-settings";
import {
  IVisualAddon,
  listVisualAddons,
  selectBareBones,
  selectFittedBones,
} from "@/tools/visuals-explorer/lib/items/visual-addons";
import { IVisualItem, listVisualItems } from "@/tools/visuals-explorer/lib/items/visual-items";
import { VisualIconService } from "@/tools/visuals-explorer/services/visual-icon";
import { VisualItemPicturesService } from "@/tools/visuals-explorer/services/visual-item-pictures";
import { VisualsService } from "@/tools/visuals-explorer/services/visuals";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

/**
 * The items the browsed roots' configs declare, and opening one as the icon it is to have.
 */
@Injectable()
export class VisualItemsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The items as last listed, kept while they are listed again. */
  private readonly listed: CommandOperation<ItemList> = new CommandOperation(this.log);

  /** The browsing they were listed for; another folder's are none of this one's. */
  @RefObservable()
  private listedFor: Nullable<SessionId> = null;

  /** The item last opened, its model open or not. */
  @RefObservable()
  private opened: Nullable<IVisualItem> = null;

  /** How the configs draw that item's icon, or none where they do not say or could not be read. */
  @RefObservable()
  private render: Nullable<IconRenderConfig> = null;

  private readonly reporter: CommandReporter = new CommandReporter(this.log);

  public constructor(
    private readonly browseService: VisualsBrowseService = inject(VisualsBrowseService),
    private readonly visualsService: VisualsService = inject(VisualsService),
    private readonly iconService: VisualIconService = inject(VisualIconService),
    private readonly picturesService: VisualItemPicturesService = inject(VisualItemPicturesService)
  ) {}

  /** The items of the folder browsed, and the sheet those without a picture of their own lie on. */
  @Computed()
  public get list(): AsyncState<ItemList> {
    return this.listedFor !== null && this.listedFor === this.browseService.roots.sessionId
      ? this.listed.state
      : AsyncState.idle();
  }

  /** Every item naming a model, or none while the configs of what is browsed are not read. */
  @Computed()
  public get items(): ReadonlyArray<IVisualItem> {
    return this.list.value
      ? listVisualItems(this.list.value.items, this.browseService.visuals.value ?? EMPTY_ARRAY)
      : EMPTY_ARRAY;
  }

  /** The item whose model is on screen as it was last listed, or none for one opened as a model. */
  @Computed()
  public get item(): Nullable<IVisualItem> {
    const opened: Nullable<IVisualItem> = this.opened;
    const source: Maybe<AssetSource> = this.visualsService.selected?.source;

    return opened &&
      source?.kind === EAssetSource.ASSET &&
      source.logicalPath === (this.render?.visual ?? opened.visual)
      ? (this.items.find((it: IVisualItem) => it.section === opened.section) ?? opened)
      : null;
  }

  /** What the icon on screen goes back to. */
  @Computed()
  public get iconDefaults(): IVisualIconSettings {
    return getDefaultVisualIconSettings(this.item, this.render);
  }

  /** The addons the item on screen can be shown with, none for one that is no weapon. */
  @Computed()
  public get addons(): ReadonlyArray<IVisualAddon> {
    const addons: Maybe<WeaponAddons> = this.item?.addons;

    return addons ? listVisualAddons(addons, this.visualsService.bones, this.visualsService.hiddenBones) : EMPTY_ARRAY;
  }

  /** Lists the items of what is browsed, unless they are listed already; one that failed is listed again. */
  @BoundAction()
  public async read(): Promise<void> {
    if (!this.list.value && !this.list.isLoading) {
      await flowResult(this.listItems());
    }
  }

  /**
   * Opens the model an item's icon is drawn from as that icon, in the cells the configs give it and drawn as they say,
   * a weapon with nothing attached.
   *
   * @param item - Item to open.
   */
  @BoundAction()
  public async open(item: IVisualItem): Promise<void> {
    this.opened = item;

    await flowResult(this.readRender(item));

    // Another was opened while this one's configs were read.
    if (this.opened !== item) {
      return;
    }

    const { render } = this;

    await this.visualsService.openAsset(
      render?.visual ?? item.visual,
      this.browseService.rootPaths,
      new Set([...selectBareBones(item.addons), ...(render?.hiddenBones ?? EMPTY_ARRAY)])
    );

    // One that failed, or that another model has taken the place of, leaves the icon as it was.
    if (this.opened === item && this.item) {
      const { density, look } = this.iconService.settings;
      const defaults: IVisualIconSettings = this.iconDefaults;
      const isLookGiven: boolean = item.iconRender.kind === EItemIconRender.SECTION && render !== null;

      // A density suits a run of items, and a look those whose configs give none; a view suits only its own kind.
      this.iconService.setSettings(
        toVisualIconSettings({ ...defaults, density, look: isLookGiven ? defaults.look : look })
      );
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

  /** Saves the icon on screen, named for the item it is of, and lists the items again: it may be that item's now. */
  @BoundAction()
  public async saveIcon(): Promise<void> {
    const isSaved: boolean = await flowResult(this.iconService.save(this.item?.section ?? null));

    if (isSaved && this.list.value) {
      await flowResult(this.listItems());
    }
  }

  /**
   * Writes how the icon on screen is drawn as a section of the configs. A weapon's is drawn bare whatever is fitted to
   * the one on screen: the configs say what comes with it.
   *
   * @returns The section's text.
   */
  public async writeSection(): Promise<string> {
    const { item, render } = this;
    const { fieldOfView, look, margin, pitch, roll, yaw } = this.iconService.settings;
    const bare: ReadonlySet<string> = selectBareBones(item?.addons ?? null);

    return visualsCommands.writeIconSection(`icon_${item?.section ?? "item"}`, {
      hiddenBones: [...this.visualsService.hiddenBones].filter((bone: string) => !bare.has(bone)),
      look: look as RenderObjectLook,
      view: { fieldOfView, margin, pitch, roll, yaw },
      visual: item ? (render?.visual ?? null) : null,
    });
  }

  /** Reads how an item just opened is drawn, by its configs or else by its kind and model, latest wins. */
  @LatestFlow()
  private *readRender(item: IVisualItem): TFlow {
    const roots: Maybe<XrayRoots> = this.browseService.roots.snapshot?.value;

    this.render = null;

    if (!roots) {
      return;
    }

    const completion: TCommandCompletion<IconRenderConfig> = yield* this.reporter.run({
      command: () => visualsCommands.readIconRender(roots, item.section),
      failure: "Could not read how the item's icon is drawn",
      name: "Read icon render",
      subject: item.section,
    });

    if (completion.error === null) {
      this.render = completion.result;
    }
  }

  /** Lists the items of what is browsed, latest wins, and lets their pictures go for the files there now. */
  @LatestFlow()
  private *listItems(): TFlow {
    const browsed: Nullable<SessionSnapshot<XrayRoots>> = this.browseService.roots.snapshot;

    if (!browsed) {
      return;
    }

    if (this.listedFor !== browsed.sessionId) {
      this.listed.reset();
      this.picturesService.clear();
      this.listedFor = browsed.sessionId;
    }

    const completion: TCommandCompletion<ItemList> = yield* this.listed.run({
      command: () => itemsCommands.listItems(browsed.value),
      failure: "Could not read the items",
      name: "List items",
      subject: describeRoots(browsed.value),
    });

    if (completion.error === null) {
      this.picturesService.clear();
    }
  }
}
