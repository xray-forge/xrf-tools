import { Injectable, OnDeactivation } from "@wirestate/core";
import { Observable, RefObservable, runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { transformError } from "@xrf/errors";
import { call, cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { fetchBulk } from "@xrf/ipc";
import { texturesBulkRoutes } from "@xrf/ipc/commands/textures-bulk";
import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import {
  EMPTY_TEXTURE_SURFACE,
  ITextureBumpAssets,
  ITextureSurfaceFiles,
  selectTextureBumpAssets,
  toTextureAspect,
} from "@/core/textures/lib/texture-surface";
import { ITextureTexels, readTextureTexels } from "@/core/textures/lib/texture-texels";

/**
 * Reads the bump pair's texels of the selected texture for the panels. The native renderer reads the body's files
 * itself.
 */
@Injectable()
export class TextureSurfaceService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  @RefObservable()
  public files: AsyncState<ITextureSurfaceFiles> = AsyncState.idle(EMPTY_TEXTURE_SURFACE);

  /** Reference of the texture the files belong to, by which a view detects a stale answer. */
  @Observable()
  public reference: Nullable<string> = null;

  @OnDeactivation()
  public onDeactivation(): void {
    this.clear();
  }

  /**
   * Reads the bump pair a texture's material binds.
   *
   * @param description - Texture as the backend resolved it, whose roots are read from.
   */
  @LatestFlow("files")
  public *load(description: TextureDescription): TFlow {
    const timer: Timer = new Timer();

    this.files = this.files.asLoading(EMPTY_TEXTURE_SURFACE);
    this.reference = null;

    try {
      const { roots } = description;
      const assets: Nullable<ITextureBumpAssets> = selectTextureBumpAssets(description);
      const bump: Nullable<ITextureTexels> = assets
        ? yield* call(this.readTexels(roots, assets.bump.logicalPath))
        : null;
      const companion: Nullable<ITextureTexels> =
        bump && assets ? yield* call(this.readTexels(roots, assets.companion.logicalPath)) : null;

      this.files = this.files.asReady({
        aspect: toTextureAspect(description),
        // Both halves or neither, since the decode samples both for every texel.
        bump: bump && companion ? { bump, companion } : null,
      });
      this.reference = description.reference;

      this.log.info(
        "Texture surface read:",
        description.reference,
        { bump: Boolean(bump), companion: Boolean(companion) },
        "in",
        formatDuration(timer.elapsed())
      );
    } catch (error: unknown) {
      const transformed: Error = transformError(error);

      this.log.error(
        "Failed to read the texture surface:",
        description.reference,
        "after",
        formatDuration(timer.elapsed()),
        transformed
      );

      this.files = this.files.asFailed(transformed, EMPTY_TEXTURE_SURFACE);
      this.reference = description.reference;
    }
  }

  public clear(): void {
    cancelFlow(this, "files");

    runInAction(() => {
      this.files = this.files.asIdle(EMPTY_TEXTURE_SURFACE);
      this.reference = null;
    });
  }

  /**
   * Reads one half of the pair, decoded by the backend from its stored layout.
   *
   * @param roots - Roots the description was resolved in.
   * @param logicalPath - Engine path of the file within those roots.
   * @returns Its texels, or null when the read failed.
   */
  private async readTexels(roots: XrayRoots, logicalPath: string): Promise<Nullable<ITextureTexels>> {
    try {
      return readTextureTexels(
        await fetchBulk(texturesBulkRoutes.readTexels(roots, { kind: EAssetSource.ASSET, logicalPath }))
      );
    } catch (error: unknown) {
      this.log.error(`Failed to read '${logicalPath}':`, transformError(error));

      return null;
    }
  }
}
