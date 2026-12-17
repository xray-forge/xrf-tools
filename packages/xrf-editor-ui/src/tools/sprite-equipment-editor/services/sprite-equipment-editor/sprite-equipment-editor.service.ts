import { path } from "@tauri-apps/api";
import { inject, Injectable, OnDeactivation, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult, Observable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { XrfApplicationError } from "@xrf/errors";
import { all, call, LeadingFlow, TFlow } from "@xrf/flow";
import { fetchBulk } from "@xrf/ipc";
import { spriteEquipmentCommands } from "@xrf/ipc/commands/sprite-equipment";
import { spriteEquipmentBulkRoutes } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { AssetSource, EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { EquipmentSpriteMetadata, EquipmentSpriteOpen } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { VANILLA_ICON_CELL_SIZE } from "@xrf/ipc/types/xrf-item";
import { EJobOutcome } from "@xrf/ipc/types/xrf-job";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EquipmentSpritePackResult } from "@xrf/ipc/types/xrf-sprite";
import { Logger } from "@xrf/logging";
import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";

import { urlToImage } from "@/core/assets/lib/url-to-image";
import { AssetService } from "@/core/assets/services";
import { KeybindCommand } from "@/core/commands";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { TCommandCompletion } from "@/core/operations/lib/command-reporter";
import { isPathPresent } from "@/core/path/presence";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";
import { describeEquipmentSheet } from "@/core/sprite-equipment/lib";
import { SpriteEquipmentPackerService } from "@/core/sprite-equipment/services/sprite-equipment-packer.service";
import { noop } from "@/lib/callbacks/noop";
import { RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND } from "@/tools/sprite-equipment-editor/commands";

/** The smallest and largest cells the lattice is drawn with, in sheet pixels. */
const LEAST_GRID_SIZE: number = 10;
const MOST_GRID_SIZE: number = 512;

/**
 * The sheet on screen: what the backend answered, and the image decoded from it.
 */
export interface IOpenEquipmentSprite {
  sessionId: string;
  metadata: EquipmentSpriteMetadata;
  image: HTMLImageElement;
}

/** The two filesystem paths a repack needs, which only an open over loose files can supply. */
export interface IEquipmentRepackTargets {
  /** The sheet to overwrite. */
  sheet: string;
  /** The configuration declaring what goes on it. */
  config: string;
}

/** The open sprite, its image lifetime, and editor actions. */
@Injectable()
export class SpriteEquipmentEditorService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** The sheet the backend holds open, and what it says of it. */
  public readonly sprite: SessionRootResource<EquipmentSpriteMetadata> = new SessionRootResource(this.log, {
    subject: "equipment sprite",
    close: spriteEquipmentCommands.closeSprite,
    restore: spriteEquipmentCommands.restoreSprite,
    adopted: (snapshot: SessionSnapshot<EquipmentSpriteMetadata>) => this.decode(snapshot),
  });

  /** The sheet's picture, decoded for each sheet adopted; the last one stays on screen while the next decodes. */
  public readonly picture: CommandOperation<IOpenEquipmentSprite> = new CommandOperation(this.log);

  /** The last repack, which a person is told about and whose failure the editor keeps showing. */
  public readonly repack: CommandOperation<Nullable<EquipmentSpritePackResult>> = new CommandOperation(this.log);

  @Observable()
  public isGridVisible: boolean = true;

  /**
   * Whether the slots the configuration claims are shaded over the picture.
   */
  @Observable()
  public isOccupancyVisible: boolean = true;

  /**
   * Directory the sprite can be rebuilt from, or null when there is nothing to rebuild from.
   */
  @Observable()
  public repackSourcePath: Nullable<string> = null;

  /** Timestamp of the last successful repack, so the status bar can confirm the write happened. */
  @Observable()
  public repackedAt: Nullable<number> = null;

  /** The cell size a person chose in place of the sheet's own, or none. */
  @Observable()
  private chosenGridSize: Nullable<number> = null;

  /** The failure a person dismissed, shown no longer while it is still the latest. */
  @Observable()
  private dismissed: Nullable<Error> = null;

  public constructor(
    private readonly assetService: AssetService = inject(AssetService),
    private readonly packerService: SpriteEquipmentPackerService = inject(SpriteEquipmentPackerService)
  ) {}

  /** Pixels a cell of the open sheet spans, as its configuration declares it. */
  @Computed()
  public get cellSize(): number {
    return this.sprite.value?.cellSize ?? VANILLA_ICON_CELL_SIZE;
  }

  /** Side of the lattice's cells in sheet pixels: the sheet's own unless another was chosen. */
  @Computed()
  public get gridSize(): number {
    return this.chosenGridSize ?? this.cellSize;
  }

  /**
   * The sheet as the editor shows it: its picture while one is held, loading while the sheet, its picture or a repack
   * is, and the latest failure of the three a person has not dismissed.
   */
  @Computed()
  public get spriteImage(): AsyncState<IOpenEquipmentSprite> {
    const value: Nullable<IOpenEquipmentSprite> = this.sprite.value ? this.picture.value : null;
    const failures: Array<Nullable<Error>> = [this.repack.error, this.sprite.error, this.picture.error];
    const error: Nullable<Error> =
      failures.find((failure: Nullable<Error>) => failure !== null && failure !== this.dismissed) ?? null;

    if (this.sprite.isLoading || this.picture.isLoading || this.repack.isLoading) {
      return AsyncState.loading(value);
    }

    if (error) {
      return AsyncState.failed(error, value);
    }

    return value ? AsyncState.ready(value) : AsyncState.idle();
  }

  /**
   * The paths a repack would write from and to, or null when this open cannot be repacked.
   */
  @Computed()
  public get repackTargets(): Nullable<IEquipmentRepackTargets> {
    const metadata: Nullable<EquipmentSpriteMetadata> = this.sprite.value;

    if (!metadata) {
      return null;
    }

    const config: Nullable<AssetSource> = metadata.open.config;
    const sheet: Nullable<string> = metadata.location.path;

    return sheet && config?.kind === EAssetSource.FILE ? { sheet, config: config.path } : null;
  }

  @OnProvision()
  public async onProvision(): Promise<void> {
    await flowResult(this.sprite.restore());
  }

  /**
   * Release the sprite's image when the editor is navigated away from; the tool's scope closes the sprite.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    this.assetService.release(this.picture.value?.image.src ?? null);
  }

  @BoundAction()
  public setGridVisibility(isVisible: boolean): void {
    this.isGridVisible = isVisible;
  }

  @BoundAction()
  public setOccupancyVisibility(isVisible: boolean): void {
    this.isOccupancyVisible = isVisible;
  }

  /**
   * Dismisses a reported failure while keeping the displayed sprite.
   */
  @BoundAction()
  public clearSpriteError(): void {
    this.dismissed = this.spriteImage.error;
  }

  @BoundAction()
  public setGridSize(size: number): void {
    this.chosenGridSize = Math.round(clamp(size, LEAST_GRID_SIZE, MOST_GRID_SIZE));
  }

  /** Reads the sheet by its own cells again. */
  @BoundAction()
  public resetGridSize(): void {
    this.chosenGridSize = null;
  }

  /**
   * Reads a sprite sheet and the configuration naming its icons.
   *
   * @param open - What to read: the trees to search, the sheet, and the configuration that annotates it. Kept by the
   *   backend so a reload repeats the request rather than the paths it happened to resolve to.
   * @returns Whether the sheet opened.
   */
  @BoundAction()
  public open(open: EquipmentSpriteOpen): Promise<boolean> {
    return flowResult(
      this.sprite.open(describeEquipmentSheet(open.sheet), (sessionId: SessionId) =>
        spriteEquipmentCommands.openSprite({ sessionId, ...open })
      )
    );
  }

  /**
   * Reads the open sprite again, from the toolbar or from `F5`.
   *
   * @returns Whether the sheet was read again.
   */
  @KeybindCommand(RELOAD_EQUIPMENT_SPRITE_KEYBIND_COMMAND, {
    isEnabled: (service: SpriteEquipmentEditorService) =>
      service.spriteImage.value !== null && !service.spriteImage.isLoading,
  })
  @BoundAction()
  public refresh(): Promise<boolean> {
    return this.reopen();
  }

  /**
   * Rebuilds the sheet from the icons unpacked beside it, then reads it again.
   *
   * @throws {XrfApplicationError} When nothing is open, or the sheet cannot be repacked: refusals the action never offers.
   */
  @LeadingFlow("repack")
  public *repackAndRefresh(): TFlow {
    const { repackSourcePath, spriteImage } = this;
    const metadata: Nullable<EquipmentSpriteMetadata> = this.sprite.value;

    if (!metadata || spriteImage.isLoading) {
      throw new XrfApplicationError("Invalid attempt to reopen project that is loading or not open.");
    }

    const targets: Nullable<IEquipmentRepackTargets> = this.repackTargets;

    // Two different refusals, kept apart because they have two different fixes: unpack the sheet first, or reopen it
    // from files a repack can actually write.
    if (!targets) {
      throw new XrfApplicationError("Invalid attempt to repack a sheet that was not opened from files on disk.");
    }

    if (!repackSourcePath) {
      throw new XrfApplicationError(`Invalid attempt to repack DDS without base icons for '${targets.sheet}'.`);
    }

    const completion: TCommandCompletion<Nullable<EquipmentSpritePackResult>> = yield* this.repack.run({
      name: "Repack equipment sprite",
      subject: targets.sheet,
      command: () =>
        flowResult(
          this.packerService.packEquipmentSprite(repackSourcePath, targets.sheet, targets.config, metadata.open.isDltx)
        ),
      failure: "Could not repack equipment sprite",
      // A busy or cancelled repack wrote nothing, so it says nothing and the sheet is not read again.
      success: (result: Nullable<EquipmentSpritePackResult>) =>
        result?.outcome === EJobOutcome.COMPLETED
          ? { details: `${repackSourcePath}\n${targets.sheet}`, title: "Repacked equipment sprite" }
          : null,
    });

    if (completion.error) {
      throw completion.error;
    }

    if (completion.result?.outcome === EJobOutcome.COMPLETED) {
      this.repackedAt = Date.now();

      yield* call(this.reopen());
    }
  }

  /**
   * Lets the sheet go, and its picture with it.
   */
  @BoundAction()
  public async close(): Promise<void> {
    const image: Nullable<string> = this.picture.value?.image.src ?? null;

    if (await flowResult(this.sprite.close())) {
      this.forget(image);
    }
  }

  @BoundAction()
  private forget(image: Nullable<string>): void {
    this.assetService.release(image);
    this.picture.reset();
    this.repack.reset();
    this.repackSourcePath = null;
    this.repackedAt = null;
  }

  /** Reads the sheet the backend holds again, in a fresh opening the held one is replaced by. */
  private reopen(): Promise<boolean> {
    const held: Nullable<SessionSnapshot<EquipmentSpriteMetadata>> = this.sprite.snapshot;

    if (!held) {
      return Promise.resolve(false);
    }

    return flowResult(
      this.sprite.refresh(describeEquipmentSheet(held.value.open.sheet), (sessionId: SessionId) =>
        spriteEquipmentCommands.reloadSprite(sessionId, held.sessionId)
      )
    );
  }

  /**
   * Decodes an adopted sheet's picture, releasing the one it replaces once it shows and any a newer sheet abandoned.
   *
   * @param snapshot - The sheet the backend answered.
   */
  private *decode(snapshot: SessionSnapshot<EquipmentSpriteMetadata>): TFlow {
    const held: Nullable<IOpenEquipmentSprite> = this.picture.value;
    const pending: Promise<IOpenEquipmentSprite> = this.spriteFromResponse(snapshot);

    let published: boolean = false;

    try {
      const completion: TCommandCompletion<IOpenEquipmentSprite> = yield* this.picture.run({
        name: "Decode equipment sprite",
        subject: describeEquipmentSheet(snapshot.value.open.sheet),
        command: () => pending,
        failure: "Could not decode the equipment sprite",
      });

      if (completion.error === null) {
        published = true;
        this.assetService.release(held?.image.src ?? null);

        yield* this.resolveRepackSource(completion.result.metadata.location.path);
      }
    } finally {
      if (!published) {
        void pending.then((sprite: IOpenEquipmentSprite) => this.assetService.release(sprite.image.src), noop);
      }
    }
  }

  /**
   * Work out whether this sprite has an unpacked icons directory beside it.
   *
   * @param spritePath - Path of the open equipment sprite.
   */
  private *resolveRepackSource(spritePath: Nullable<string>): TFlow {
    if (!spritePath) {
      // An archived sheet has no directory to look beside, which is not a failure - it is a sheet nothing can repack.
      this.repackSourcePath = null;

      return;
    }

    try {
      // The directory does not depend on the extension, so both go out together rather than one after the other.
      const [directory, extension] = yield* all([path.dirname(spritePath), path.extname(spritePath)] as const);
      const name: string = yield* call(path.basename(spritePath, extension));
      const sourcePath: string = yield* call(path.join(directory, name));
      const isPresent: boolean = yield* call(isPathPresent(sourcePath));

      this.repackSourcePath = isPresent ? sourcePath : null;
    } catch (error) {
      this.log.error("Failed to resolve repack source directory:", error);

      this.repackSourcePath = null;
    }
  }

  private async spriteFromResponse(response: SessionSnapshot<EquipmentSpriteMetadata>): Promise<IOpenEquipmentSprite> {
    const { sessionId, value: metadata } = response;

    const preview: ArrayBuffer = await fetchBulk(spriteEquipmentBulkRoutes.readPreview(sessionId));
    const url: string = this.assetService.create(new Blob([preview], { type: "image/png" }));

    try {
      return { sessionId, metadata, image: await urlToImage(url) };
    } catch (error) {
      this.assetService.release(url);
      throw error;
    }
  }
}
