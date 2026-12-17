import { inject, Injectable } from "@wirestate/core";
import { BoundAction, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { fetchBulk } from "@xrf/ipc";
import { assetsBulkRoutes } from "@xrf/ipc/commands/assets-bulk";
import { EAssetSource } from "@xrf/ipc/types/xrf-editor-core";
import { XrayLogicalPath, XrayRoots } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { urlToImage } from "@/core/assets/lib/url-to-image";
import { AssetService } from "@/core/assets/services";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

/** One texture icons are drawn from. */
interface IVisualItemPicture {
  /** The texture, or none while it is read and where it cannot be. */
  image: Nullable<HTMLImageElement>;
}

/**
 * The textures items' icons are drawn from in the browsed roots, an inventory sheet as much as an icon of its own: each
 * read once, when first asked for.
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
   * @param texture - Texture an icon is drawn from.
   * @returns The picture, or none until it is asked for and read.
   */
  public find(texture: XrayLogicalPath): Nullable<HTMLImageElement> {
    return this.pictures.get(texture)?.image ?? null;
  }

  /**
   * Reads a texture's picture, unless it was asked for already.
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

      // The pictures have been let go meanwhile, and this one with them.
      if (this.pictures.get(texture) !== asked) {
        return;
      }

      const url: string = this.assetService.create(new Blob([png], { type: "image/png" }));
      const image: HTMLImageElement = await urlToImage(url);

      if (this.pictures.get(texture) === asked) {
        runInAction(() => {
          this.pictures = new Map(this.pictures).set(texture, { image });
        });
      } else {
        this.assetService.release(url);
      }
    } catch (error: unknown) {
      this.log.warn("Failed to read an item's picture:", texture, transformError(error));
    }
  }

  /** Lets every picture go, for what is asked for next to be read again. */
  @BoundAction()
  public clear(): void {
    this.pictures.forEach(({ image }: IVisualItemPicture) => this.assetService.release(image?.src ?? null));
    this.pictures = new Map();
  }
}
