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

/** Below this many viewport pixels a cell is narrower than the lines around it, so the lattice stops being drawn. */
const MINIMUM_LEGIBLE_CELL: number = 4;

/** Everything one frame of the overlay is drawn from. */
export interface IEquipmentGridFrame {
  /** The lattice and its sprites. */
  layout: IEquipmentLayout;
  /** The slots of the new sheet on screen, shaded in place of the claims; none while it is the open sheet's. */
  slots: Nullable<ReadonlyArray<IEquipmentDraftSlot>>;
  /** Where the sheet sits in the viewport. */
  transform: IPanZoomTransform;
  /** Viewport size in css pixels. */
  viewport: IPanZoomSize;
  palette: IEquipmentGridPalette;
  /** Whether the lattice lines are drawn at all. Selection is shown either way. */
  isGridVisible: boolean;
  /** Whether the slots are shaded. The region past the picture is marked either way. */
  isOccupancyVisible: boolean;
  hoveredCell: Nullable<TEquipmentCell>;
  selectedCell: Nullable<TEquipmentCell>;
  /** The slot of the new sheet the selected cell is in, marked whole in place of the cell. */
  selectedSlot: Nullable<IEquipmentDraftSlot>;
  /** Where the slot being dragged would go, or null while none is. */
  draggedCells: Nullable<Rect<number>>;
  /** Whether it cannot go there. */
  isDragRefused: boolean;
}

/**
 * Draws one frame of the grid overlay, back to front.
 *
 * @param context - Prepared context, already cleared and scaled to css pixels.
 * @param frame - What to draw.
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
 * Shades the part of the lattice the picture cannot cover.
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
 */
function paintOutsideSheet(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  for (const rect of toOutsideSheetRects(frame.layout.grid)) {
    fillRect(context, toViewportRect(frame.transform, rect), frame.palette.outside);
  }
}

/**
 * Shades what the configuration claims, or what became of each slot of a new sheet, then outlines whatever claims more
 * than the picture holds.
 *
 * A declared slot is shaded more strongly than a probable one, so an inference never reads as something authored.
 *
 * Per rectangle rather than per cell: walking the lattice is thirteen thousand lookups a frame on the extended tree's
 * sheet to shade two thousand rectangles. A slot several sections share is shaded once and outlined (`toClaimShades`).
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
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
 * Draws the lattice lines, clipped to what the viewport can see.
 *
 * By line index rather than by walking cells, and only the indices on screen are visited: at a fitted extended tree
 * sheet that is a few hundred lines instead of thirteen thousand cells. One path for all of them, because a stroke per
 * line is a state change per line.
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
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
 * Marks the cell under the pointer.
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
 */
function paintHoveredCell(context: CanvasRenderingContext2D, frame: IEquipmentGridFrame): void {
  if (frame.hoveredCell) {
    fillRect(context, toCellViewportRect(frame, frame.hoveredCell), frame.palette.hover);
  }
}

/**
 * Marks the cell whose sprites are being shown, or the slot being looked at, whose picture stays clear.
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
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
 * Outlines where the slot being dragged would go, in the selection's colour where it can and the error's where not.
 *
 * @param context - Context to draw into.
 * @param frame - What to draw.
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
 * @param frame - Frame being drawn.
 * @param cell - Cell as `[row, column]`.
 * @returns Where that cell lands in the viewport.
 */
function toCellViewportRect(frame: IEquipmentGridFrame, cell: TEquipmentCell): IPanZoomRect {
  return toViewportRect(frame.transform, toCellRect(frame.layout.grid, cell));
}

/**
 * @param frame - Frame being drawn.
 * @param cells - Rectangle in cells.
 * @returns Where that rectangle lands in the viewport.
 */
function toCellsViewportRect(frame: IEquipmentGridFrame, cells: Rect<number>): IPanZoomRect {
  return toViewportRect(frame.transform, toSheetRect(frame.layout.grid.size, cells));
}
