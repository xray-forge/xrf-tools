import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ViewportControls } from "@xrf/ui/media/viewport-controls";
import { cn } from "@xrf/ui/theme";
import { PointerEvent, ReactElement, useCallback, useRef } from "react";

import { RenderFailureCover, RenderFrameReadout } from "@/core/render/components/overlay";
import { RenderSurface } from "@/core/render/components/RenderSurface";
import { DOLLY_STEP } from "@/core/render/lib/frame/render-dolly";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { TextureRenderService } from "@/core/textures/services/texture-render";

/**
 * Last pointer position of a light drag, so each move applies only its own delta.
 */
interface IDragOrigin {
  x: number;
  y: number;
}

/**
 * Selected texture on a lit body, shaded as the engine shades it.
 */
export function TextureSurface({
  "data-testid": dataTestId = "texture-surface",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const viewportService: NativeViewportService = useInjection(NativeViewportService);
  const renderService: TextureRenderService = useInjection(TextureRenderService);
  const deviceService: RenderDeviceService = useInjection(RenderDeviceService);

  const dragRef = useRef<Nullable<IDragOrigin>>(null);

  // Set once the renderer has read the texture and could not lay it on the body.
  const failure: Nullable<string> = renderService.baseFailure;

  const onPointerDown = useCallback((event: PointerEvent<HTMLDivElement>): void => {
    // A Shift drag moves the light; it is captured before the viewport sees it, which would pan.
    if (!event.shiftKey) {
      return;
    }

    event.stopPropagation();
    dragRef.current = { x: event.clientX, y: event.clientY };
    event.currentTarget.setPointerCapture(event.pointerId);
  }, []);

  const onPointerMove = useCallback(
    (event: PointerEvent<HTMLDivElement>): void => {
      const origin: Nullable<IDragOrigin> = dragRef.current;

      if (!origin) {
        return;
      }

      renderService.dragLight(event.clientX - origin.x, event.clientY - origin.y);

      dragRef.current = { x: event.clientX, y: event.clientY };
    },
    [renderService]
  );

  const onPointerEnd = useCallback((event: PointerEvent<HTMLDivElement>): void => {
    if (event.type === "lostpointercapture" && event.target !== event.currentTarget) {
      return;
    }

    if (!dragRef.current) {
      return;
    }

    dragRef.current = null;

    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  }, []);

  const onZoomIn = useCallback((): void => renderService.dolly(1 / DOLLY_STEP), [renderService]);

  const onZoomOut = useCallback((): void => renderService.dolly(DOLLY_STEP), [renderService]);

  const onReset = useCallback((): void => renderService.reset(), [renderService]);

  return (
    <div data-testid={dataTestId} id={id} className={cn("relative flex min-h-0 min-w-0 grow", className)}>
      <div
        className={cn("min-h-0 min-w-0 grow overflow-hidden", failure ? "invisible" : null)}
        onPointerDownCapture={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={onPointerEnd}
        onPointerCancel={onPointerEnd}
        onLostPointerCapture={onPointerEnd}
      >
        <RenderSurface host={viewportService} />
      </div>

      {failure ? (
        <div className={"absolute inset-0 flex items-center justify-center"}>
          <EmptyState title={"Nothing to lay on a surface"} description={failure} />
        </div>
      ) : null}

      {failure || viewportService.failure ? null : (
        <>
          <RenderFrameReadout report={viewportService.frame} device={deviceService.device} />

          <ViewportControls onZoomIn={onZoomIn} onZoomOut={onZoomOut} onReset={onReset} />
        </>
      )}

      <RenderFailureCover failure={viewportService.failure} />
    </div>
  );
}
