import { Rect } from "@xrf/ipc/types/xrf-math";

/** An image standing in place of whatever a sheet shows under it. */
export interface IEquipmentSheetLayer {
  cells: Rect<number>;
  image: HTMLImageElement;
}

/** What a sheet looks like: one image, and those laid on it. */
export interface IEquipmentSheetPicture {
  /** Pixels a cell spans on every image of it. */
  cellSize: number;
  /** As large as the sheet. */
  image: HTMLImageElement;
  /** From the lowest to the topmost. */
  layers: ReadonlyArray<IEquipmentSheetLayer>;
}

/**
 * @param first - Cells of a sheet.
 * @param second - Others of it.
 * @returns Whether any cell is in both.
 */
export function isRectOverlapping(first: Rect<number>, second: Rect<number>): boolean {
  return (
    first.x < second.x + second.width &&
    second.x < first.x + first.width &&
    first.y < second.y + second.height &&
    second.y < first.y + first.height
  );
}

/**
 * @param outer - Cells of a sheet.
 * @param inner - Others of it.
 * @returns Whether the first hold every one of the second.
 */
export function isRectCovering(outer: Rect<number>, inner: Rect<number>): boolean {
  return (
    outer.x <= inner.x &&
    outer.y <= inner.y &&
    outer.x + outer.width >= inner.x + inner.width &&
    outer.y + outer.height >= inner.y + inner.height
  );
}

/**
 * Leaves of a sheet's picture only what is seen in some of its cells.
 *
 * @param picture - The whole sheet's.
 * @param cells - Where to look.
 * @returns The layers seen there, and whether the image under them is.
 */
export function toSeenLayers(
  picture: IEquipmentSheetPicture,
  cells: Rect<number>
): { isImageSeen: boolean; layers: ReadonlyArray<IEquipmentSheetLayer> } {
  const layers: Array<IEquipmentSheetLayer> = picture.layers.filter((layer: IEquipmentSheetLayer) =>
    isRectOverlapping(layer.cells, cells)
  );
  const covering: number = layers
    .map((layer: IEquipmentSheetLayer) => isRectCovering(layer.cells, cells))
    .lastIndexOf(true);

  return { isImageSeen: covering < 0, layers: layers.slice(Math.max(covering, 0)) };
}
