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
 * Decoded images of the new sheets.
 *
 * An image id identifies its content, so an image shared by several sheets, or redrawn unchanged, is read once.
 */
export class EquipmentDraftImages {
  private readonly images: Map<ContentId, Promise<HTMLImageElement>> = new Map();

  public constructor(private readonly assetService: AssetService) {}

  /**
   * Reads the images of a new sheet that are not held yet.
   *
   * @param draftId - Session that holds the sheet.
   * @param draft - Metadata of the sheet.
   * @returns The sheet's picture, once every image is decoded.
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
   * Releases every image except those of one sheet.
   *
   * @param draft - Sheet to keep, or null to release all.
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
    // A pending read may fail because its own sheet was released, so it is tried again through this one.
    const image: Promise<HTMLImageElement> =
      this.images.get(imageId)?.catch(() => this.fetchImage(draftId, imageId)) ?? this.fetchImage(draftId, imageId);

    this.images.set(imageId, image);

    // A failed read is forgotten, so the next one tries again.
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
