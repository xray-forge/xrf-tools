import { IPanZoomRect, IPanZoomSize, IPanZoomTransform, toViewportRect } from "@xrf/math";

import { IEquipmentSheetPicture, toSheetRect } from "@/core/sprite-equipment/lib";

/** Everything one frame of a sheet's layers is drawn from. */
export interface IEquipmentLayersFrame {
  picture: IEquipmentSheetPicture;
  /** Pixels of the content a cell spans, which is laid out apart from how fine the picture is. */
  cellSize: number;
  /** Where the content sits in the viewport. */
  transform: IPanZoomTransform;
  /** Viewport size in css pixels. */
  viewport: IPanZoomSize;
}

/**
 * Draws the layers of a sheet on screen, the lowest first, each in place of what is under it.
 *
 * @param context - Prepared context, already cleared and scaled to css pixels.
 * @param frame - What to draw.
 */
export function paintEquipmentLayers(context: CanvasRenderingContext2D, frame: IEquipmentLayersFrame): void {
  const { cellSize, picture, transform, viewport } = frame;

  // The image's own pixels once they are larger than the screen's, as those are what is being looked at then.
  context.imageSmoothingEnabled = transform.scale * cellSize <= picture.cellSize;
  context.imageSmoothingQuality = "high";

  for (const { cells, crop, image } of picture.layers) {
    const rect: IPanZoomRect = toViewportRect(transform, toSheetRect(cellSize, cells));

    if (rect.x < viewport.width && rect.y < viewport.height && rect.x + rect.width > 0 && rect.y + rect.height > 0) {
      const source: IPanZoomRect = crop
        ? toSheetRect(picture.cellSize, crop)
        : { height: image.naturalHeight, width: image.naturalWidth, x: 0, y: 0 };

      context.clearRect(rect.x, rect.y, rect.width, rect.height);
      context.drawImage(
        image,
        source.x,
        source.y,
        source.width,
        source.height,
        rect.x,
        rect.y,
        rect.width,
        rect.height
      );
    }
  }
}
