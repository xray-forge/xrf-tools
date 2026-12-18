import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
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

/** Items of a slot laid in other cells together: every item of it, or some leaving the rest where it lies. */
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
 * A sheet's picture with its items laid elsewhere, as a save writes it. Items of a slot that go to the same cells go
 * together and carry its picture there: each slot every item left is emptied, those left in place that lay over it are
 * drawn again, and the cells each goes to are emptied and given its picture. A slot some items stay in keeps its own,
 * so those leaving take a copy. A slot shown by a layer of its own lends that layer; one shown by the image is cut from
 * it. Its twin is the backend's `EquipmentSheetMoves::list_patches`, which paints the file by the same rule.
 *
 * @param picture - A sheet's picture.
 * @param laid - Every item of the sheet, where the picture shows it.
 * @param placed - The same items in the same order, where they are to lie.
 * @returns The picture with them where they are to lie.
 */
export function toPlacedPicture(
  picture: IEquipmentSheetPicture,
  laid: ReadonlyArray<EquipmentSprite>,
  placed: ReadonlyArray<EquipmentSprite>
): IEquipmentSheetPicture {
  const moves: Array<IEquipmentSlotMove> = [];
  const kept: Array<Rect<number>> = [];

  laid.forEach(({ cells: from }: EquipmentSprite, index: number) => {
    const to: Rect<number> = placed[index].cells;

    if (isSameRect(from, to)) {
      kept.push(from);
    } else if (!moves.some((move: IEquipmentSlotMove) => isSameRect(move.from, from) && isSameRect(move.to, to))) {
      moves.push({ from, to });
    }
  });

  if (moves.length === 0) {
    return picture;
  }

  const vacated: Array<Rect<number>> = moves
    .map(({ from }: IEquipmentSlotMove) => from)
    .filter(
      (from: Rect<number>, index: number, all: ReadonlyArray<Rect<number>>) =>
        !kept.some((cells: Rect<number>) => isSameRect(cells, from)) &&
        all.findIndex((other: Rect<number>) => isSameRect(other, from)) === index
    );

  function toLayer(from: Rect<number>, to: Rect<number>): IEquipmentSheetLayer {
    const own: Maybe<IEquipmentSheetLayer> = picture.layers.find((layer: IEquipmentSheetLayer) =>
      isSameRect(layer.cells, from)
    );

    return own ? { ...own, cells: to } : { cells: to, crop: from, image: picture.image };
  }

  function isVacated(cells: Rect<number>): boolean {
    return vacated.some((from: Rect<number>) => isSameRect(cells, from));
  }

  const restored: Array<IEquipmentSheetLayer> = kept
    .filter(
      (cells: Rect<number>, index: number) =>
        vacated.some((from: Rect<number>) => isRectOverlapping(from, cells)) &&
        kept.findIndex((other: Rect<number>) => isSameRect(other, cells)) === index &&
        !picture.layers.some((layer: IEquipmentSheetLayer) => isSameRect(layer.cells, cells))
    )
    .map((cells: Rect<number>) => toLayer(cells, cells));

  return {
    ...picture,
    holes: [...picture.holes, ...vacated, ...moves.map(({ to }: IEquipmentSlotMove) => to)],
    layers: [
      ...picture.layers.filter((layer: IEquipmentSheetLayer) => !isVacated(layer.cells)),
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
