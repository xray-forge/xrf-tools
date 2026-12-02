import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelRenderService } from "@/core/level/services/level-render";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";
import { LevelViewerCaptureResultService } from "@/tools/level-viewer/services/level-viewer-capture-result";
import { LevelViewerListService } from "@/tools/level-viewer/services/level-viewer-list";
import { LevelViewerObjectsService } from "@/tools/level-viewer/services/level-viewer-objects";
import { LevelViewerRecordingService } from "@/tools/level-viewer/services/level-viewer-recording";
import { LevelViewerScreenshotService } from "@/tools/level-viewer/services/level-viewer-screenshot";
import { LevelViewerSnapshotService } from "@/tools/level-viewer/services/level-viewer-snapshot";

export { LevelViewerTool as Component } from "./LevelViewerTool";

export const container: IContainerDefinition = {
  bindings: [
    LevelViewerListService,
    LevelLoadService,
    LevelConsoleProfileService,
    LevelRenderService,
    LevelViewService,
    LevelViewerCaptureService,
    LevelViewerCaptureResultService,
    LevelViewerObjectsService,
    LevelViewerRecordingService,
    LevelViewerScreenshotService,
    LevelViewerSnapshotService,
    LevelViewportService,
    LevelWeatherService,
  ],
};
