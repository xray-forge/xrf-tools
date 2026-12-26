import { Rect } from "@xrf/ipc/types/xrf-math";
import { toPanZoomTransform } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IImageViewportView } from "@xrf/ui/media/image-viewport";
import { Theme, useTheme } from "@xrf/ui/theme/styles";
import { ReactElement, useCallback, useMemo } from "react";

import { IEquipmentLayout, TEquipmentCell } from "@/core/sprite-equipment/lib";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import {
  IEquipmentGridPalette,
  paintEquipmentGrid,
  toEquipmentGridPalette,
} from "@/tools/sprite-equipment-editor/lib/scene";

import { EquipmentViewCanvas } from "../EquipmentViewCanvas";

interface IEquipmentGridCanvasProps extends BaseComponentProps {
  view: IImageViewportView;
  layout: IEquipmentLayout;
  slots: Nullable<ReadonlyArray<IEquipmentDraftSlot>>;
  isGridVisible: boolean;
  isOccupancyVisible: boolean;
  hoveredCell: Nullable<TEquipmentCell>;
  selectedCell: Nullable<TEquipmentCell>;
  selectedSlot: Nullable<IEquipmentDraftSlot>;
  draggedCells: Nullable<Rect<number>>;
  isDragRefused: boolean;
}

/**
 * Canvas over the sheet with its lattice, shading and selection.
 */
export function EquipmentGridCanvas({
  "data-testid": dataTestId = "equipment-grid-canvas",
  id,
  className,
  view,
  layout,
  slots,
  isGridVisible,
  isOccupancyVisible,
  hoveredCell,
  selectedCell,
  selectedSlot,
  draggedCells,
  isDragRefused,
}: IEquipmentGridCanvasProps): ReactElement {
  const theme: Theme = useTheme();
  const palette: IEquipmentGridPalette = useMemo(() => toEquipmentGridPalette(theme), [theme]);

  const onPaint = useCallback(
    (context: CanvasRenderingContext2D): void => {
      paintEquipmentGrid(context, {
        draggedCells,
        hoveredCell,
        isDragRefused,
        isGridVisible,
        isOccupancyVisible,
        layout,
        palette,
        selectedCell,
        selectedSlot,
        slots,
        transform: toPanZoomTransform(view.controller.get(), view.content, view.viewport),
        viewport: view.viewport,
      });
    },
    [
      draggedCells,
      hoveredCell,
      isDragRefused,
      isGridVisible,
      isOccupancyVisible,
      layout,
      palette,
      selectedCell,
      selectedSlot,
      slots,
      view,
    ]
  );

  return <EquipmentViewCanvas data-testid={dataTestId} id={id} className={className} view={view} onPaint={onPaint} />;
}
