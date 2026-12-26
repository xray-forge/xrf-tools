import { toPanZoomTransform } from "@xrf/math";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IImageViewportView } from "@xrf/ui/media/image-viewport";
import { ReactElement, useCallback } from "react";

import { IEquipmentSheetPicture } from "@/core/sprite-equipment/lib";
import { paintEquipmentLayers } from "@/tools/sprite-equipment-editor/lib/scene";

import { EquipmentViewCanvas } from "./EquipmentViewCanvas";

interface IEquipmentLayersCanvasProps extends BaseComponentProps {
  view: IImageViewportView;
  picture: IEquipmentSheetPicture;
  /** Cell side in pixels of the view's content. */
  cellSize: number;
}

/**
 * Canvas that draws the layers of a sheet's picture over its base image.
 */
export function EquipmentLayersCanvas({
  "data-testid": dataTestId = "equipment-layers-canvas",
  id,
  className,
  view,
  picture,
  cellSize,
}: IEquipmentLayersCanvasProps): ReactElement {
  const onPaint = useCallback(
    (context: CanvasRenderingContext2D): void =>
      paintEquipmentLayers(context, {
        cellSize,
        picture,
        transform: toPanZoomTransform(view.controller.get(), view.content, view.viewport),
        viewport: view.viewport,
      }),
    [cellSize, picture, view]
  );

  return <EquipmentViewCanvas data-testid={dataTestId} id={id} className={className} view={view} onPaint={onPaint} />;
}
