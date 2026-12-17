import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { IImageViewportView } from "@xrf/ui/media/image-viewport";
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useLayoutEffect, useRef } from "react";

import { prepareCanvas } from "@/tools/sprite-equipment-editor/lib/scene";

interface IEquipmentViewCanvasProps extends BaseComponentProps {
  view: IImageViewportView;
  /** Draws one frame on a cleared context in css pixels; kept as it is between renders that change nothing it draws. */
  onPaint: (context: CanvasRenderingContext2D) => void;
}

/**
 * A canvas over the whole view of a sheet, painted anew whenever the camera moves or what it paints changes.
 */
export function EquipmentViewCanvas({
  "data-testid": dataTestId = "equipment-view-canvas",
  id,
  className,
  view,
  onPaint,
}: IEquipmentViewCanvasProps): ReactElement {
  const { controller, viewport } = view;
  const canvasRef = useRef<Nullable<HTMLCanvasElement>>(null);

  const draw = useCallback((): void => {
    const context: Nullable<CanvasRenderingContext2D> = prepareCanvas(canvasRef.current, viewport);

    if (context) {
      onPaint(context);
    }
  }, [onPaint, viewport]);

  // Layout rather than passive, so it is painted in the same frame that placed the picture under it and the two never
  // disagree for a frame after a resize or a reopen.
  useLayoutEffect(() => {
    draw();

    return controller.subscribe(draw);
  }, [controller, draw]);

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
