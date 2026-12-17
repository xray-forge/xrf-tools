import { toPanZoomTransform } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IImageViewportView } from "@xrf/ui/media/image-viewport";
import { cn } from "@xrf/ui/theme";
import { Theme, useTheme } from "@xrf/ui/theme/styles";
import { ReactElement, useCallback, useLayoutEffect, useMemo, useRef } from "react";

import { IEquipmentLayout, TEquipmentCell } from "@/core/sprite-equipment/lib";
import { IEquipmentDraftSlot } from "@/tools/sprite-equipment-editor/lib/draft";
import {
  IEquipmentGridPalette,
  paintEquipmentGrid,
  prepareCanvas,
  toEquipmentGridPalette,
} from "@/tools/sprite-equipment-editor/lib/scene";

interface IEquipmentGridCanvasProps extends BaseComponentProps {
  view: IImageViewportView;
  layout: IEquipmentLayout;
  slots: Nullable<ReadonlyArray<IEquipmentDraftSlot>>;
  isGridVisible: boolean;
  isOccupancyVisible: boolean;
  hoveredCell: Nullable<TEquipmentCell>;
  selectedCell: Nullable<TEquipmentCell>;
  selectedSlot: Nullable<IEquipmentDraftSlot>;
}

/**
 * The lattice, drawn over the sheet as one canvas.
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
}: IEquipmentGridCanvasProps): ReactElement {
  const theme: Theme = useTheme();
  const canvasRef = useRef<Nullable<HTMLCanvasElement>>(null);

  const palette: IEquipmentGridPalette = useMemo(() => toEquipmentGridPalette(theme), [theme]);

  const draw = useCallback((): void => {
    const context: Nullable<CanvasRenderingContext2D> = prepareCanvas(canvasRef.current, view.viewport);

    if (!context) {
      return;
    }

    paintEquipmentGrid(context, {
      hoveredCell,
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
  }, [hoveredCell, isGridVisible, isOccupancyVisible, layout, palette, selectedCell, selectedSlot, slots, view]);

  // Layout rather than passive, so the overlay is painted in the same frame that placed the picture under it and the
  // two never disagree for a frame after a resize or a reopen.
  useLayoutEffect(() => {
    draw();

    return view.controller.subscribe(draw);
  }, [draw, view.controller]);

  return (
    <canvas
      ref={canvasRef}
      data-testid={dataTestId}
      aria-hidden={true}
      id={id}
      className={cn("absolute top-0 left-0 h-full w-full", className)}
    />
  );
}
