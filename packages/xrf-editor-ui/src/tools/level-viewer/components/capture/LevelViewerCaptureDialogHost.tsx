import { useInjection } from "@wirestate/react";
import { ReactElement } from "react";

import { LevelViewerCaptureDialog } from "@/tools/level-viewer/components/capture/LevelViewerCaptureDialog";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";

/**
 * Host that shows the map capture dialog while it is open.
 */
export function LevelViewerCaptureDialogHost(): ReactElement {
  const captureService: LevelViewerCaptureService = useInjection(LevelViewerCaptureService);

  return captureService.isOpen ? <LevelViewerCaptureDialog /> : <></>;
}
