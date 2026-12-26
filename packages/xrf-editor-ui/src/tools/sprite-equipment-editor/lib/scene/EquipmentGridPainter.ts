import { Rect } from "@xrf/ipc/types/xrf-math";
import { IPanZoomRect, IPanZoomSize, IPanZoomTransform, toViewportRect } from "@xrf/math";
import { Nullable } from "@xrf/types";

import {
  IEquipmentGrid,
  IEquipmentLayout,
  TEquipmentCell,
  toCellRect,
  toOutsideSheetRects,
  toSheetRect,
} from "@/core/sprite-equipment/lib";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";

import { IEquipmentGridPalette, toClaimShades, toDraftFill } from "./equipment-grid-palette";
import { fillRect, strokeRect, toHairline } from "./EquipmentGridPainter.utils";

/**
 * Smallest cell the lattice is drawn for, in viewport pixels; below it the lines would cover the cells.
 */
const MINIMUM_LEGIBLE_CELL: number = 4;

/**
 * Input of one frame of the grid overlay.
 */
export interface IEquipmentGridFrame {
  /** Lattice of the sheet and its sprites. */
  layout: IEquipmentLayout;
  /** Slots of the new sheet, shaded instead of the claimed ones; null while the open sheet is shown. */
  slots: Nullable<ReadonlyArray<IEquipmentDraftSlot>>;
  /** Position and scale of the sheet in the viewport. */
  transform: IPanZoomTransform;
  /** Viewport size in CSS pixels. */
  viewport: IPanZoomSize;
  palette: IEquipmentGridPalette;
  /** Whether the lattice lines are drawn; the selection is drawn either way. */
  isGridVisible: boolean;
  /** Whether slots are shaded; the area outside the sheet is marked either way. */
  isOccupancyVisible: boolean;
  hoveredCell: Nullable<TEquipmentCell>;
  selectedCell: Nullable<TEquipmentCell>;
  /** Slot of the new sheet at the selected cell, outlined instead of the cell. */
  selectedSlot: Nullable<IEquipmentDraftSlot>;
  /** Target cells of the dragged slot, or null while nothing is dragged. */
  draggedCells: Nullable<Rect<number>>;
  /** Whether the dragged slot cannot be placed at the target. */
  isDragRefused: boolean;
}

/**
 * Draws one frame of the grid overlay, back to front.
 *
 * @param context - Cleared context, scaled to CSS pixels.
 * @param frame - Frame to draw.
 */
export function paintEquipmentGrid(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  paintOutsideSheet(context, frame);
  paintOccupancy(context, frame);
  paintLattice(context, frame);
  paintHoveredCell(context, frame);
  paintSelectedCell(context, frame);
  paintDraggedSlot(context, frame);
}

/**
 * Shades the part of the lattice outside the sheet.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintOutsideSheet(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  for (const rect of toOutsideSheetRects(frame.layout.grid)) {
    fillRect(context, toViewportRect(frame.transform, rect), frame.palette.outside);
  }
}

/**
 * Shades the claimed slots, or the new sheet's slots by status, then outlines the sprites that reach outside the sheet.
 *
 * Rectangles are drawn instead of cells: the extended tree's sheet has about two thousand rectangles and thirteen
 * thousand cells.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintOccupancy(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  const { layout, palette } = frame;

  if (!frame.isOccupancyVisible) {
    return;
  }

  if (frame.slots) {
    for (const slot of frame.slots) {
      const fill: Nullable<string> = toDraftFill(palette, slot.status);

      if (fill) {
        fillRect(context, toCellsViewportRect(frame, slot.picture.cells), fill);
      }
    }
  } else {
    for (const shade of toClaimShades(palette, layout.sprites)) {
      const rect: IPanZoomRect = toCellsViewportRect(frame, shade.cells);

      fillRect(context, rect, shade.fill);

      if (shade.isShared) {
        strokeRect(context, rect, palette.sharedEdge, 1);
      }
    }
  }

  for (const sprite of layout.outside) {
    strokeRect(context, toCellsViewportRect(frame, sprite.cells), palette.outsideEdge, 1);
  }
}

/**
 * Draws the lattice lines within the viewport.
 *
 * All lines share one path, because a stroke per line is slower.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintLattice(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  const { isGridVisible, palette, transform, viewport } = frame;
  const grid: IEquipmentGrid = frame.layout.grid;
  const step: number = grid.size * transform.scale;

  if (!isGridVisible || step < MINIMUM_LEGIBLE_CELL) {
    return;
  }

  const firstColumn: number = Math.max(0, Math.floor(-transform.offsetX / step));
  const lastColumn: number = Math.min(grid.columns, Math.ceil((viewport.width - transform.offsetX) / step));
  const firstRow: number = Math.max(0, Math.floor(-transform.offsetY / step));
  const lastRow: number = Math.min(grid.rows, Math.ceil((viewport.height - transform.offsetY) / step));

  const top: number = transform.offsetY + firstRow * step;
  const bottom: number = transform.offsetY + lastRow * step;
  const left: number = transform.offsetX + firstColumn * step;
  const right: number = transform.offsetX + lastColumn * step;

  context.beginPath();

  for (let column = firstColumn; column <= lastColumn; column++) {
    const x: number = toHairline(transform.offsetX + column * step);

    context.moveTo(x, top);
    context.lineTo(x, bottom);
  }

  for (let row = firstRow; row <= lastRow; row++) {
    const y: number = toHairline(transform.offsetY + row * step);

    context.moveTo(left, y);
    context.lineTo(right, y);
  }

  context.strokeStyle = palette.line;
  context.lineWidth = 1;
  context.stroke();
}

/**
 * Shades the cell under the pointer.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintHoveredCell(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  if (frame.hoveredCell) {
    fillRect(context, toCellViewportRect(frame, frame.hoveredCell), frame.palette.hover);
  }
}

/**
 * Marks the selected cell, or outlines the selected slot of the new sheet without shading its picture.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintSelectedCell(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  if (frame.selectedSlot) {
    strokeRect(context, toCellsViewportRect(frame, frame.selectedSlot.picture.cells), frame.palette.selectedEdge, 2);

    return;
  }

  if (!frame.selectedCell) {
    return;
  }

  const rect: IPanZoomRect = toCellViewportRect(frame, frame.selectedCell);

  fillRect(context, rect, frame.palette.selected);
  strokeRect(context, rect, frame.palette.selectedEdge, 2);
}

/**
 * Outlines the target of the dragged slot, in the error colour when it cannot be placed there.
 *
 * @param context - Context to draw into.
 * @param frame - Frame to draw.
 */
function paintDraggedSlot(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  if (frame.draggedCells) {
    strokeRect(
      context,
      toCellsViewportRect(frame, frame.draggedCells),
      frame.isDragRefused ? frame.palette.refusedEdge : frame.palette.selectedEdge,
      2
    );
  }
}

/**
 * Converts a cell to viewport pixels.
 *
 * @param frame - Frame being drawn.
 * @param cell - Cell as `[row, column]`.
 * @returns Its rectangle in the viewport.
 */
function toCellViewportRect(frame: IEquipmentGridFrame, cell: TEquipmentCell): IPanZoomRect {
  return toViewportRect(frame.transform, toCellRect(frame.layout.grid, cell));
}

/**
 * Converts a rectangle of cells to viewport pixels.
 *
 * @param frame - Frame being drawn.
 * @param cells - Rectangle in cells.
 * @returns Its rectangle in the viewport.
 */
function toCellsViewportRect(frame: IEquipmentGridFrame, cells: Rect<number>): IPanZoomRect {
  return toViewportRect(frame.transform, toSheetRect(frame.layout.grid.size, cells));
}
