import { RenderDeviceReport, RenderFrameReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { ILevelViewerImage } from "@/tools/level-viewer/lib/files/level-viewer-image";
import { ILevelViewerSnapshot } from "@/tools/level-viewer/lib/snapshot/level-viewer-snapshot";

/**
 * Screenshot in the viewer: its image and the view it shows.
 */
export interface ILevelViewerScreenshot extends ILevelViewerImage {
  /** View at the time of the saved frame, which the report contains. */
  view: ILevelViewerSnapshot;
}

/**
 * Written report of a screenshot: its path and the cost of the frame.
 */
export interface ILevelViewerScreenshotReportFile {
  path: string;
  frame: RenderFrameReport;
}

/**
 * Report of a screenshot: the view in the format of File › Export view, with the image, the frame's cost and the GPU.
 */
export interface ILevelViewerScreenshotReport extends ILevelViewerSnapshot {
  screenshot: {
    file: string;
    width: number;
    height: number;
    /** Whether GPU timing was enabled only for the screenshot, to time the frame's passes. */
    isTimingSwitched: boolean;
  };
  frame: RenderFrameReport;
  /** GPU that drew the frame, or null when the renderer had none as the report was written. */
  device: Nullable<RenderDeviceReport>;
}
