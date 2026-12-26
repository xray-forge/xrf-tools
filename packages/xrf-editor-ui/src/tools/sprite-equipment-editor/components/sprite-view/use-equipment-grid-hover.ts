import { IPanZoomPoint } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { useCallback, useState } from "react";

import { IEquipmentLayout, isSameCell, TEquipmentCell, toCellAt } from "@/core/sprite-equipment/lib";

/**
 * Cell under the pointer, with the handler that updates it.
 */
export interface IEquipmentGridHover {
  hoveredCell: Nullable<TEquipmentCell>;
  /** Receives the pointer's position in sheet pixels, or null when it leaves. */
  onPointerMove: (point: Nullable<IPanZoomPoint>) => void;
}

/**
 * Tracks the cell under the pointer.
 *
 * @param layout - Layout of the sheet, or null while nothing is open.
 * @returns The hovered cell and its handler.
 */
export function useEquipmentGridHover(layout: Nullable<IEquipmentLayout>): IEquipmentGridHover {
  const [hoveredCell, setHoveredCell] = useState<Nullable<TEquipmentCell>>(null);

  const onPointerMove = useCallback(
    (point: Nullable<IPanZoomPoint>): void => {
      const cell: Nullable<TEquipmentCell> = layout && point ? toCellAt(layout.grid, point.x, point.y) : null;

      // Keeps the same tuple within a cell, so the overlay is not repainted on every pointer move.
      setHoveredCell((current: Nullable<TEquipmentCell>) => (isSameCell(current, cell) ? current : cell));
    },
    [layout]
  );

  return { hoveredCell, onPointerMove };
}
