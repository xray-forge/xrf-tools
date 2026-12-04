import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { ReactElement } from "react";

import { LevelRenderService } from "@/core/level/services/level-render";
import { RenderFrameReadout } from "@/core/render/components/overlay";
import { RenderDeviceService } from "@/core/render/services/render-device.service";

/**
 * What the frame just drawn cost, laid over the viewport that drew it.
 */
export function LevelViewportMetrics({
  "data-testid": dataTestId = "level-viewport-metrics",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const renderService: LevelRenderService = useInjection(LevelRenderService);
  const deviceService: RenderDeviceService = useInjection(RenderDeviceService);

  return (
    <RenderFrameReadout
      data-testid={dataTestId}
      id={id}
      className={className}
      report={renderService.frame}
      device={deviceService.device}
    />
  );
}
