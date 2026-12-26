import { IPanZoomRect, IPanZoomSize, IPanZoomTransform, toViewportRect } from "@xrf/math";

import { IEquipmentSheetPicture, toSheetRect } from "@/core/sprite-equipment/lib";

/**
 * Input of one frame of a sheet's layers.
 */
export interface IEquipmentLayersFrame {
  picture: IEquipmentSheetPicture;
  /** Cell side in pixels of the content, which does not depend on the picture's resolution. */
  cellSize: number;
  /** Position and scale of the content in the viewport. */
  transform: IPanZoomTransform;
  /** Viewport size in CSS pixels. */
  viewport: IPanZoomSize;
}

/**
 * Draws the layers of a sheet's picture, the lowest first, each replacing what is under it.
 *
 * @param context - Cleared context, scaled to CSS pixels.
 * @param frame - Frame to draw.
 */
export function paintEquipmentLayers(context: CanvasRenderingContext2D, frame: IEquipmentLayersFrame): void {
  const { cellSize, picture, transform, viewport } = frame;

  // Magnified pixels are drawn sharp, so they can be inspected.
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
