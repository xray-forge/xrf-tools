import { Rect } from "@xrf/ipc/types/xrf-math";
import { EquipmentSprite } from "@xrf/ipc/types/xrf-sprite";
import { Maybe, Nullable } from "@xrf/types";

/**
 * Image drawn over part of a sheet, replacing what is under it.
 */
export interface IEquipmentSheetLayer {
  cells: Rect<number>;
  image: HTMLImageElement;
  /** Cells of the image to show, for an image as large as the sheet; null shows the whole image in `cells`. */
  crop: Nullable<Rect<number>>;
}

/**
 * Picture of a sheet: one base image and the layers over it.
 */
export interface IEquipmentSheetPicture {
  /** Pixels per cell in every image of the picture. */
  cellSize: number;
  /** Base image, as large as the sheet. */
  image: HTMLImageElement;
  /** Cells where the base image is hidden, as if empty; the layers draw over them. */
  holes: ReadonlyArray<Rect<number>>;
  /** Layers from the lowest to the topmost. */
  layers: ReadonlyArray<IEquipmentSheetLayer>;
}

/**
 * Move of a slot's items to other cells: all of them, or some while the rest stay.
 */
export interface IEquipmentSlotMove {
  from: Rect<number>;
  to: Rect<number>;
}

/**
 * Returns whether two rectangles share any cell.
 *
 * @param first - Rectangle in cells.
 * @param second - Rectangle in cells.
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
 * Returns whether one rectangle covers every cell of another.
 *
 * @param outer - Rectangle in cells that may cover the other.
 * @param inner - Rectangle in cells that may be covered.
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
 * Finds what is visible of a sheet's picture in some cells.
 *
 * @param picture - Picture of the whole sheet.
 * @param cells - Cells to look at.
 * @returns The layers visible there, and whether the base image is.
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
 * Returns a sheet's picture with its items moved, as a save writes it.
 *
 * - Items of one slot that move to the same cells move together and take its picture there.
 * - A slot that every item left is emptied, and staying slots that overlap it are drawn again.
 * - A slot where some items stay keeps its picture, and those leaving take a copy.
 * - The target cells are emptied before the moved picture is drawn.
 *
 * A slot drawn by its own layer moves that layer; one drawn by the base image is cropped from it. The backend's
 * `EquipmentSheetMoves::list_patches` paints the file by the same rules, so keep both in step.
 *
 * @param picture - Current picture of the sheet.
 * @param laid - Every item of the sheet, at the cells the picture shows it in.
 * @param placed - The same items in the same order, at their new cells.
 * @returns The picture with the items at their new cells.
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
 * Returns whether two rectangles are equal.
 *
 * @param first - Rectangle in cells.
 * @param second - Rectangle in cells.
 */
export function isSameRect(first: Rect<number>, second: Rect<number>): boolean {
  return first.x === second.x && first.y === second.y && first.width === second.width && first.height === second.height;
}
