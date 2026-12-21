import { fetchBulk } from "@xrf/ipc";
import { spriteEquipmentBulkRoutes } from "@xrf/ipc/commands/sprite-equipment-bulk";
import { ContentId } from "@xrf/ipc/types/xrf-editor-core";
import { EquipmentDraftEntry, EquipmentSheetDraftMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Nullable } from "@xrf/types";

import { AssetService } from "@/core/assets/services";
import { IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { noop } from "@/lib/callbacks/noop";

/**
 * The decoded images of the new sheets held, each read once however many of the sheets show it: an image is named by
 * its bytes, so one drawn again as it was is read once too.
 */
export class EquipmentDraftImages {
  private readonly images: Map<ContentId, Promise<HTMLImageElement>> = new Map();

  public constructor(private readonly assetService: AssetService) {}

  /**
   * @param draftId - The handle a new sheet is held under.
   * @param draft - The sheet.
   * @returns Its picture, once every image of it is decoded.
   */
  public async read(draftId: SessionId, draft: EquipmentSheetDraftMetadata): Promise<IEquipmentSheetPicture> {
    const [image, ...entries] = await Promise.all(
      [draft.groundId, ...draft.entries.map((entry: EquipmentDraftEntry) => entry.imageId)].map((imageId: ContentId) =>
        this.readImage(draftId, imageId)
      )
    );

    return {
      cellSize: draft.density,
      holes: [],
      image,
      layers: draft.entries.map((entry: EquipmentDraftEntry, index: number) => ({
        cells: entry.picture.cells,
        crop: null,
        image: entries[index],
      })),
    };
  }

  /**
   * Lets go of every image but those of one sheet.
   *
   * @param draft - The sheet still shown, or null for none.
   */
  public retain(draft: Nullable<EquipmentSheetDraftMetadata>): void {
    const retained: Set<ContentId> = new Set(
      draft ? [draft.groundId, ...draft.entries.map((entry: EquipmentDraftEntry) => entry.imageId)] : []
    );

    for (const [imageId, image] of this.images) {
      if (!retained.has(imageId)) {
        this.images.delete(imageId);
        void image.then(({ src }: HTMLImageElement) => this.assetService.release(src), noop);
      }
    }
  }

  private readImage(draftId: SessionId, imageId: ContentId): Promise<HTMLImageElement> {
    // One asked of a sheet let go since may fail for that alone, and this sheet holds it as well.
    const image: Promise<HTMLImageElement> =
      this.images.get(imageId)?.catch(() => this.fetchImage(draftId, imageId)) ?? this.fetchImage(draftId, imageId);

    this.images.set(imageId, image);

    // Forgotten where it failed, so it is asked for again.
    image.catch(() => {
      if (this.images.get(imageId) === image) {
        this.images.delete(imageId);
      }
    });

    return image;
  }

  private async fetchImage(draftId: SessionId, imageId: ContentId): Promise<HTMLImageElement> {
    const png: ArrayBuffer = await fetchBulk(spriteEquipmentBulkRoutes.readDraftImage(draftId, imageId));

    return this.assetService.createImage(new Blob([png], { type: "image/png" }));
  }
}
