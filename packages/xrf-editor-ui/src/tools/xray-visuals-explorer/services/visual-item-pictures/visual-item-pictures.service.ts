import { inject, Injectable } from "@wirestate/core";
import { BoundAction, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { fetchBulk } from "@xrf/ipc";
import { assetsBulkRoutes } from "@xrf/ipc/commands/assets-bulk";
import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { XrayLogicalPath, XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { VisualsBrowseService } from "@/tools/xray-visuals-explorer/services/visuals-browse";

/**
 * Picture of a texture that icons are drawn from.
 */
interface IVisualItemPicture {
  /** Decoded texture, or null while it is read or when it cannot be. */
  image: Nullable<HTMLImageElement>;
}

/**
 * Reads the textures that item icons are drawn from in the browsed roots, both inventory sheets and single icons.
 *
 * Each texture is read once, on its first request.
 */
@Injectable()
export class VisualItemPicturesService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  @RefObservable()
  private pictures: ReadonlyMap<XrayLogicalPath, IVisualItemPicture> = new Map();

  public constructor(
    private readonly assetService: AssetService = inject(AssetService),
    private readonly browseService: VisualsBrowseService = inject(VisualsBrowseService)
  ) {}

  /**
   * Returns the picture of a texture.
   *
   * @param texture - Texture an icon is drawn from.
   * @returns The picture, or null when it is not read yet or cannot be.
   */
  public find(texture: XrayLogicalPath): Nullable<HTMLImageElement> {
    return this.pictures.get(texture)?.image ?? null;
  }

  /**
   * Reads the picture of a texture, unless it was requested before.
   *
   * @param texture - Texture to read.
   */
  @BoundAction()
  public async read(texture: XrayLogicalPath): Promise<void> {
    const roots: Maybe<XrayRoots> = this.browseService.roots.snapshot?.value;

    if (!roots || this.pictures.has(texture)) {
      return;
    }

    const asked: IVisualItemPicture = { image: null };

    this.pictures = new Map(this.pictures).set(texture, asked);

    try {
      const png: ArrayBuffer = await fetchBulk(
        assetsBulkRoutes.readTexture(roots, { kind: EAssetSource.ASSET, logicalPath: texture })
      );

      // The pictures were cleared during the read, so this one is dropped too.
      if (this.pictures.get(texture) !== asked) {
        return;
      }

      const image: HTMLImageElement = await this.assetService.createImage(new Blob([png], { type: "image/png" }));

      if (this.pictures.get(texture) === asked) {
        runInAction(() => {
          this.pictures = new Map(this.pictures).set(texture, { image });
        });
      } else {
        this.assetService.release(image.src);
      }
    } catch (error: unknown) {
      this.log.warn("Failed to read an item's picture:", texture, transformError(error));
    }
  }

  /**
   * Releases every picture, so the next request reads its texture again.
   */
  @BoundAction()
  public clear(): void {
    this.pictures.forEach(({ image }: IVisualItemPicture) => this.assetService.release(image?.src ?? null));
    this.pictures = new Map();
  }
}
