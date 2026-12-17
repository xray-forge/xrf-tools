import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { DialogHeader } from "@xrf/ui/dialog/header";
import { Dialog, DialogActions, DialogContent } from "@xrf/ui/dialog/modal";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { MapOutlinedIcon as MapIcon } from "@xrf/ui/icons/map-outlined";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback, useId, useState } from "react";

import { JobProgressView } from "@/core/jobs/components/JobProgressView";
import { IJobState } from "@/core/jobs/lib";
import { ILevelCapture } from "@/tools/level-viewer/lib/capture/level-captured";
import { ILevelMapParameters } from "@/tools/level-viewer/lib/map/level-map-capture";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";

import { LevelViewerMapParameters } from "./LevelViewerMapParameters";
import { LevelViewerMapResult } from "./LevelViewerMapResult";

/**
 * The level viewer's capture of a level map: what it captures and with what, then its progress while it captures, then
 * the map with what can be done with it, its deletion confirmed in place. It stays open, and cannot be closed, while a
 * capture runs. Drawn only while open, so nothing of one opening is left for the next.
 */
export function LevelViewerCaptureDialog({
  "data-testid": dataTestId = "level-viewer-capture-dialog",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const captureService: LevelViewerCaptureService = useInjection(LevelViewerCaptureService);
  const resultService: LevelViewerCaptureResultService = useInjection(LevelViewerCaptureResultService);
  const titleId: string = useId();
  const [isDeleteArmed, setDeleteArmed] = useState<boolean>(false);
  const mapParameters: Nullable<ILevelMapParameters> = captureService.mapParameters;
  const captured: Nullable<ILevelCapture> = resultService.captured;
  const job: Nullable<IJobState> = captureService.operation.job;
  const isCapturing: boolean = captureService.isCapturing;
  const isExporting: boolean = resultService.isExporting;

  const onClose = useCallback(() => captureService.close(), [captureService]);

  const onCapture = useCallback(() => void captureService.capture(), [captureService]);

  const onStop = useCallback(() => captureService.stop(), [captureService]);

  const onBack = useCallback(() => resultService.back(), [resultService]);

  const onExport = useCallback(() => void resultService.exportAs(), [resultService]);

  const onReveal = useCallback(() => void resultService.reveal(), [resultService]);

  const onCopyImage = useCallback(() => void resultService.copyImage(), [resultService]);

  const onCopyPath = useCallback(() => void resultService.copyPath(), [resultService]);

  const onArmDelete = useCallback(() => setDeleteArmed(true), []);

  const onDisarmDelete = useCallback(() => setDeleteArmed(false), []);

  const onDelete = useCallback(() => {
    setDeleteArmed(false);
    void resultService.remove();
  }, [resultService]);

  return (
    <Dialog
      data-testid={dataTestId}
      id={id}
      className={className}
      aria-labelledby={titleId}
      open={true}
      maxWidth={captured ? "lg" : "md"}
      fullWidth={true}
      onClose={onClose}
    >
      <DialogHeader
        title={"Level map"}
        titleId={titleId}
        icon={<MapIcon fontSize={"small"} />}
        closeLabel={"Close the capture"}
        onClose={isCapturing || isExporting ? undefined : onClose}
      />

      <DialogContent className={"flex flex-col gap-4 px-dialog"}>
        {isCapturing ? (
          <div className={"flex flex-col gap-2"}>
            <Typography variant={"body2"}>
              Drawing the level map tile by tile in place of the viewport; the view comes back as it was once it ends.
            </Typography>
            {job ? <JobProgressView job={job} onCancel={onStop} /> : null}
          </div>
        ) : captured ? (
          <LevelViewerMapResult map={captured.image} />
        ) : mapParameters ? (
          <LevelViewerMapParameters parameters={mapParameters} />
        ) : null}
      </DialogContent>

      <DialogActions className={"px-dialog"}>
        {isCapturing ? (
          <Button disabled={job === null} onClick={onStop}>
            Stop
          </Button>
        ) : captured && isDeleteArmed ? (
          <>
            <Typography className={"mr-auto text-error"} variant={"body2"}>
              Delete the level map?
            </Typography>
            <Button onClick={onDisarmDelete}>Keep</Button>
            <Button color={"error"} variant={"contained"} onClick={onDelete}>
              Delete for good
            </Button>
          </>
        ) : captured ? (
          <>
            <Button className={"mr-auto"} color={"error"} disabled={isExporting} onClick={onArmDelete}>
              Delete
            </Button>
            <Button disabled={isExporting} onClick={onBack}>
              Back to parameters
            </Button>
            <Button onClick={onReveal}>Show in folder</Button>
            <Button onClick={onCopyPath}>Copy path</Button>
            <Button onClick={onCopyImage}>Copy image</Button>
            <Button variant={"contained"} disabled={isExporting} onClick={onExport}>
              {isExporting ? "Exporting…" : "Export…"}
            </Button>
          </>
        ) : (
          <>
            <Button onClick={onClose}>Close</Button>
            <Button variant={"contained"} disabled={!captureService.canCapture} onClick={onCapture}>
              Capture
            </Button>
          </>
        )}
      </DialogActions>
    </Dialog>
  );
}
