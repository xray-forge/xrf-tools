import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, Observable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { fetchBulk } from "@xrf/ipc";
import { assetsBulkRoutes } from "@xrf/ipc/commands/assets-bulk";
import { texturesCommands } from "@xrf/ipc/commands/textures";
import { AssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { ETextureSource, TextureDescription, TextureSource } from "@xrf/ipc/types/xrf-editor-textures";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { createRoots } from "@/core/assets/lib/roots";

/**
 * Request to inspect a texture, with the roots needed to repeat it.
 */
interface ITextureSelectionRequest {
  readonly source: TextureSource;
  readonly roots: XrayRoots;
}

/**
 * Selects the texture on screen and loads its description and picture.
 */
@Injectable()
export class TextureSelectionService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Description of the selected texture, idle when none is selected. */
  @Observable()
  public selected: AsyncState<TextureDescription> = AsyncState.idle();

  /** Selected texture decoded to PNG, idle for a descriptor without a texture. */
  @Observable()
  public preview: AsyncState<ArrayBuffer> = AsyncState.idle();

  /**
   * Last request, kept for a retry even when describing the texture fails.
   *
   * It is not observable, since nothing renders it.
   */
  private attempt: Nullable<ITextureSelectionRequest> = null;

  /**
   * Reference of the texture on screen, or null when none is.
   */
  @Computed()
  public get reference(): Nullable<string> {
    return this.selected.value?.reference ?? null;
  }

  /**
   * Roots the texture was resolved in, or null when none is on screen.
   */
  @Computed()
  public get roots(): Nullable<XrayRoots> {
    return this.selected.value?.roots ?? null;
  }

  /**
   * Extra tree searched when a loose file is opened. A request keeps the roots it was made with.
   */
  private assetRoot: Nullable<string> = null;

  /**
   * Sets the extra tree a loose file is resolved against, from the next open on.
   *
   * @param path - The tree, or null to search only the file's own neighbourhood.
   */
  @BoundAction()
  public setAssetRoot(path: Nullable<string>): void {
    this.assetRoot = path;
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.clear();
  }

  /**
   * Cancels loading and drops the selected texture, its picture and the retry request.
   */
  public clear(): void {
    cancelFlow(this, "selected");

    runInAction(() => {
      this.selected = this.selected.asIdle();
      this.preview = this.preview.asIdle();
      this.attempt = null;
    });
  }

  /**
   * Opens a loose texture or descriptor from disk.
   *
   * @param path - Filesystem path of the `.dds` or `.thm`.
   */
  @LatestFlow("selected")
  public *openFile(path: string): TFlow {
    yield* this.describe({ kind: ETextureSource.FILE, path }, this.toFileRoots(path));
  }

  /**
   * Opens a texture from a listing.
   *
   * @param source - Source as the listing reported it.
   * @param roots - Roots of the listing, used unless the source is a loose file.
   */
  @LatestFlow("selected")
  public *open(source: TextureSource, roots: XrayRoots): TFlow {
    yield* this.describe(source, source.kind === ETextureSource.FILE ? this.toFileRoots(source.path) : roots);
  }

  /**
   * Repeats the last request with its original source and roots, or does nothing when there is none.
   */
  @LatestFlow("selected")
  public *retry(): TFlow {
    const attempt: Nullable<ITextureSelectionRequest> = this.attempt;

    if (!attempt) {
      return;
    }

    yield* this.describe(attempt.source, attempt.roots);
  }

  /**
   * Returns the roots of a loose file: its own tree first, then the extra one.
   *
   * @param path - Filesystem path of the file.
   */
  private toFileRoots(path: string): XrayRoots {
    return createRoots([this.assetRoot], path);
  }

  /**
   * Resolves a texture and selects it, then decodes its picture.
   *
   * @param source - Source naming the texture.
   * @param roots - Roots the source is resolved in.
   */
  private *describe(source: TextureSource, roots: XrayRoots): TFlow {
    const timer: Timer = new Timer();

    this.attempt = { source, roots };
    this.selected = this.selected.asLoading();

    try {
      const description: TextureDescription = yield* call(texturesCommands.describe(source, roots));

      this.selected = this.selected.asReady(description);

      this.log.info("Texture described:", description.reference, "in", formatDuration(timer.elapsed()));

      yield* this.decode(description);
    } catch (error: unknown) {
      const transformed: Error = transformError(error);

      this.log.error(
        "Failed to inspect texture:",
        source.kind === ETextureSource.FILE ? source.path : source.reference,
        "after",
        formatDuration(timer.elapsed()),
        transformed
      );

      this.selected = this.selected.asFailed(transformed, null);
      this.preview = this.preview.asIdle();
    }
  }

  /**
   * Decodes the selected texture into a PNG for the webview.
   *
   * @param description - The texture just resolved.
   */
  private *decode(description: TextureDescription): TFlow {
    const source: Nullable<AssetSource> = description.textureSource;

    if (!source) {
      this.preview = this.preview.asIdle();

      return;
    }

    const timer: Timer = new Timer();

    this.preview = this.preview.asLoading(null);

    try {
      const bytes: ArrayBuffer = yield* call(fetchBulk(assetsBulkRoutes.readTexture(description.roots, source)));

      this.preview = this.preview.asReady(bytes);

      this.log.info(
        "Texture preview decoded:",
        description.reference,
        bytes.byteLength,
        "bytes, in",
        formatDuration(timer.elapsed())
      );
    } catch (error: unknown) {
      const transformed: Error = transformError(error);

      this.log.error(
        "Failed to decode texture:",
        description.reference,
        source,
        "after",
        formatDuration(timer.elapsed()),
        transformed
      );

      this.preview = this.preview.asFailed(transformed, null);
    }
  }
}
