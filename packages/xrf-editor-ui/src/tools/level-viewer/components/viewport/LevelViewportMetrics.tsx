import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { RenderFrameReadout } from "@/core/render/components/overlay";
import { NativeViewportService } from "@/core/render/services/native-viewport";
import { RenderDeviceService } from "@/core/render/services/render-device";

/**
 * What the frame just drawn cost, laid over the viewport that drew it.
 */
export function LevelViewportMetrics({
  "data-testid": dataTestId = "level-viewport-metrics",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const nativeViewportService: NativeViewportService = useInjection(NativeViewportService);
  const deviceService: RenderDeviceService = useInjection(RenderDeviceService);

  return (
    <RenderFrameReadout
      data-testid={dataTestId}
      id={id}
      className={className}
      report={nativeViewportService.frame}
      device={deviceService.device}
    />
  );
}
