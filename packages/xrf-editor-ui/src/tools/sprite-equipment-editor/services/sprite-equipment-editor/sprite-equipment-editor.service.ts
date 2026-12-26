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

/**
 * Limits of the lattice's cell side, in sheet pixels.
 */
const LEAST_GRID_SIZE: number = 10;
const MOST_GRID_SIZE: number = 512;

/**
 * Sheet on screen: its session, metadata and decoded image.
 */
export interface IOpenEquipmentSprite {
  sessionId: string;
  metadata: EquipmentSpriteMetadata;
  image: HTMLImageElement;
}

/**
 * Files a repack uses, known only for a sheet opened from loose files.
 */
export interface IEquipmentRepackTargets {
  /** Sheet to overwrite. */
  sheet: string;
  /** Config that declares the icons. */
  config: string;
}

/**
 * Service that holds the open sheet and its picture, the view options of its lattice, and repacks it.
 */
@Injectable()
export class SpriteEquipmentEditorService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Session of the open sheet, with its metadata. */
  public readonly sprite: SessionRootResource<EquipmentSpriteMetadata> = new SessionRootResource(this.log, {
    subject: "equipment sprite",
    close: spriteEquipmentCommands.closeSprite,
    restore: spriteEquipmentCommands.restoreSprite,
    adopted: (snapshot: SessionSnapshot<EquipmentSpriteMetadata>) => this.decode(snapshot),
  });

  /** Decoded picture of the sheet; the previous one stays while the next is decoded. */
  public readonly picture: CommandOperation<IOpenEquipmentSprite> = new CommandOperation(this.log);

  /** Last repack, whose failure the editor shows until it is dismissed. */
  public readonly repack: CommandOperation<Nullable<EquipmentSpritePackResult>> = new CommandOperation(this.log);

  @Observable()
  public isGridVisible: boolean = true;

  /**
   * Whether the claimed slots are shaded over the picture.
   */
  @Observable()
  public isOccupancyVisible: boolean = true;

  /**
   * Directory of unpacked icons beside the sheet, or null when there is none.
   */
  @Observable()
  public repackSourcePath: Nullable<string> = null;

  /** Time of the last completed repack, in milliseconds since the epoch, or null. */
  @Observable()
  public repackedAt: Nullable<number> = null;

  /** Lattice cell size the user chose, or null for the sheet's own. */
  @Observable()
  private chosenGridSize: Nullable<number> = null;

  /** Failure the user dismissed, which is no longer shown. */
  @Observable()
  private dismissed: Nullable<Error> = null;

  public constructor(
    private readonly assetService: AssetService = inject(AssetService),
    private readonly packerService: SpriteEquipmentPackerService = inject(SpriteEquipmentPackerService)
  ) {}

  /**
   * Cell side of the open sheet in pixels, as its config declares it.
   */
  @Computed()
  public get cellSize(): number {
    return this.sprite.value?.cellSize ?? VANILLA_ICON_CELL_SIZE;
  }

  /**
   * Cell side of the lattice in sheet pixels, the sheet's own by default.
   */
  @Computed()
  public get gridSize(): number {
    return this.chosenGridSize ?? this.cellSize;
  }

  /**
   * Sheet as the editor shows it.
   *
   * It is loading while the sheet is read or decoded or a repack runs, and failed by the first failure of these that is
   * not dismissed. The last picture is kept in both states.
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
   * Files a repack would use, or null when the sheet was not opened from loose files.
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
   * Releases the image when the tool is left; the tool's scope closes the sheet.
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
   * Dismisses the shown failure and keeps the picture.
   */
  @BoundAction()
  public clearSpriteError(): void {
    this.dismissed = this.spriteImage.error;
  }

  @BoundAction()
  public setGridSize(size: number): void {
    this.chosenGridSize = Math.round(clamp(size, LEAST_GRID_SIZE, MOST_GRID_SIZE));
  }

  /**
   * Returns the lattice to the sheet's own cell size.
   */
  @BoundAction()
  public resetGridSize(): void {
    this.chosenGridSize = null;
  }

  /**
   * Opens a sheet with the config that names its icons.
   *
   * @param open - Roots to search, the sheet and its config. The backend keeps the request, and a reload repeats it.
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
   * Reads the open sheet again from disk.
   *
   * @returns Whether it was read.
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
   * @throws {XrfApplicationError} When no sheet is open, one is loading, or it cannot be repacked.
   */
  @LeadingFlow("repack")
  public *repackAndRefresh(): TFlow {
    const { repackSourcePath, spriteImage } = this;
    const metadata: Nullable<EquipmentSpriteMetadata> = this.sprite.value;

    if (!metadata || spriteImage.isLoading) {
      throw new XrfApplicationError("Invalid attempt to reopen project that is loading or not open.");
    }

    const targets: Nullable<IEquipmentRepackTargets> = this.repackTargets;

    // Separate errors, because the fixes differ: open the sheet from loose files, or unpack its icons first.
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
      // A repack that was busy or cancelled wrote nothing, so there is no notice.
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
   * Closes the sheet and releases its picture.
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

  /**
   * Reads the open sheet again into a new session, which replaces the current one.
   */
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
   * Decodes the picture of an opened sheet, then releases the previous one.
   *
   * A picture that is not shown, because a newer sheet replaced it, is released too.
   *
   * @param snapshot - Snapshot of the opened sheet.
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
   * Looks for a directory of unpacked icons beside the sheet, named after it.
   *
   * @param spritePath - Path of the sheet, or null for an archived one, which cannot be repacked.
   */
  private *resolveRepackSource(spritePath: Nullable<string>): TFlow {
    if (!spritePath) {
      this.repackSourcePath = null;

      return;
    }

    try {
      // Requested together, because neither depends on the other.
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

    return {
      sessionId,
      metadata,
      image: await this.assetService.createImage(new Blob([preview], { type: "image/png" })),
    };
  }
}
