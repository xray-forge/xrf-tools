import { Rect } from "@xrf/ipc/types/xrf-math";
import { Maybe, Nullable } from "@xrf/types";

/** An image standing in place of whatever a sheet shows under it. */
export interface IEquipmentSheetLayer {
  cells: Rect<number>;
  image: HTMLImageElement;
  /** The cells of the image shown, one as large as the sheet; the whole image, as large as the cells, without them. */
  crop: Nullable<Rect<number>>;
}

/** What a sheet looks like: one image, and those laid on it. */
export interface IEquipmentSheetPicture {
  /** Pixels a cell spans on every image of it. */
  cellSize: number;
  /** As large as the sheet. */
  image: HTMLImageElement;
  /** Cells where the image is not seen, as though it were empty there; the layers lie over them. */
  holes: ReadonlyArray<Rect<number>>;
  /** From the lowest to the topmost. */
  layers: ReadonlyArray<IEquipmentSheetLayer>;
}

/** A slot laid elsewhere, with every item of it. */
export interface IEquipmentSlotMove {
  from: Rect<number>;
  to: Rect<number>;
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
  const isHidden: boolean = picture.holes.some((hole: Rect<number>) => isRectCovering(hole, cells));

  return { isImageSeen: covering < 0 && !isHidden, layers: layers.slice(Math.max(covering, 0)) };
}

/**
 * A sheet's picture with slots laid elsewhere, as a save writes it: each slot's cells are emptied where it was and where
 * it goes, the slots left in place that lay over where one was are drawn again, and each moved one is drawn where it
 * goes. A slot shown by a layer of its own takes that layer along; one shown by the image is cut from it. Its twin is
 * the backend's `EquipmentSheetMoves::list_patches`, which paints the file by the same rule.
 *
 * @param picture - The sheet's picture with every slot where its configs lay it.
 * @param moves - The slots laid elsewhere.
 * @param kept - The cells of every slot left in place.
 * @returns The picture with them moved.
 */
export function toMovedPicture(
  picture: IEquipmentSheetPicture,
  moves: ReadonlyArray<IEquipmentSlotMove>,
  kept: ReadonlyArray<Rect<number>>
): IEquipmentSheetPicture {
  if (moves.length === 0) {
    return picture;
  }

  function toLayer(from: Rect<number>, to: Rect<number>): IEquipmentSheetLayer {
    const own: Maybe<IEquipmentSheetLayer> = picture.layers.find((layer: IEquipmentSheetLayer) =>
      isSameRect(layer.cells, from)
    );

    return own ? { ...own, cells: to } : { cells: to, crop: from, image: picture.image };
  }

  function isVacated(cells: Rect<number>): boolean {
    return moves.some(({ from }: IEquipmentSlotMove) => isRectOverlapping(from, cells));
  }

  function isMoved(layer: IEquipmentSheetLayer): boolean {
    return moves.some(({ from }: IEquipmentSlotMove) => isSameRect(layer.cells, from));
  }

  const restored: Array<IEquipmentSheetLayer> = kept
    .filter(
      (cells: Rect<number>, index: number) =>
        isVacated(cells) &&
        kept.findIndex((other: Rect<number>) => isSameRect(other, cells)) === index &&
        !picture.layers.some((layer: IEquipmentSheetLayer) => isSameRect(layer.cells, cells))
    )
    .map((cells: Rect<number>) => toLayer(cells, cells));

  return {
    ...picture,
    holes: [...picture.holes, ...moves.flatMap(({ from, to }: IEquipmentSlotMove) => [from, to])],
    layers: [
      ...picture.layers.filter((layer: IEquipmentSheetLayer) => !isMoved(layer)),
      ...restored,
      ...moves.map(({ from, to }: IEquipmentSlotMove) => toLayer(from, to)),
    ],
  };
}

/**
 * @param first - Cells of a sheet.
 * @param second - Others of it.
 * @returns Whether they are the same cells.
 */
export function isSameRect(first: Rect<number>, second: Rect<number>): boolean {
  return first.x === second.x && first.y === second.y && first.width === second.width && first.height === second.height;
}
