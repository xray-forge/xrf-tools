import { useInjection } from "@wirestate/react";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";

/**
 * Opaque cover over the viewport while a level map is captured, when the view is held in the capture's look.
 */
export function LevelViewerCaptureCover({
  "data-testid": dataTestId = "level-viewer-capture-cover",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const captureService: LevelViewerCaptureService = useInjection(LevelViewerCaptureService);

  if (!captureService.isCapturing) {
    return <></>;
  }

  return (
    <div
      data-testid={dataTestId}
      id={id}
      className={cn("absolute inset-0 z-20 flex items-center justify-center bg-viewport-backdrop", className)}
    >
      <DelayedProgress isOnViewport={true} label={"Capturing the level map…"} />
    </div>
  );
}
