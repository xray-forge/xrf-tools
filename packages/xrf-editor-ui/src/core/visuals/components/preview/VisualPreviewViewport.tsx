import { useInjection } from "@wirestate/react";
import { ViewportControls } from "@xrf/ui/media/viewport-controls";
import { ReactElement, ReactNode, useCallback } from "react";

import { RenderFailureCover, RenderFrameReadout } from "@/core/render/components/overlay";
import { RenderSurface } from "@/core/render/components/RenderSurface";
import { DOLLY_STEP } from "@/core/render/lib/frame/render-dolly";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";
import { IVisualRenderSource, VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { VisualRenderService } from "@/core/visuals/services/visual-render";

interface IVisualPreviewViewportProps {
  /** Overlay shown over the viewport instead of the camera controls. */
  overlay?: ReactNode;
}

/**
 * Viewport of the open visual, with the frame readout and the camera controls.
 */
export function VisualPreviewViewport({ overlay }: IVisualPreviewViewportProps): ReactElement {
  const viewportService: NativeViewportService = useInjection(NativeViewportService);
  const renderService: VisualRenderService = useInjection(VisualRenderService);
  const source: IVisualRenderSource = useInjection(VISUAL_RENDER_SOURCE);
  const deviceService: RenderDeviceService = useInjection(RenderDeviceService);

  const onZoomIn = useCallback((): void => renderService.dolly(1 / DOLLY_STEP), [renderService]);

  const onZoomOut = useCallback((): void => renderService.dolly(DOLLY_STEP), [renderService]);

  const onReset = useCallback((): void => renderService.resetCamera(), [renderService]);

  return (
    <div className={"relative size-full"}>
      <div className={"size-full overflow-hidden"}>
        <RenderSurface host={viewportService} />
      </div>

      {source.model && !viewportService.failure ? (
        <>
          <RenderFrameReadout report={viewportService.frame} device={deviceService.device} />

          {overlay ?? <ViewportControls onZoomIn={onZoomIn} onZoomOut={onZoomOut} onReset={onReset} />}
        </>
      ) : null}

      <RenderFailureCover failure={viewportService.failure} />
    </div>
  );
}
