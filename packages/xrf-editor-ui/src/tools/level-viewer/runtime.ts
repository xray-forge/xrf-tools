import { Container } from "@wirestate/core";

import { LevelCameraService } from "@/core/level/services/level-camera";
import { LevelCapturesService } from "@/core/level/services/level-captures";
import { LevelConsoleProfileService } from "@/core/level/services/level-console-profile";
import { LevelDrawingService } from "@/core/level/services/level-drawing";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelPicksService } from "@/core/level/services/level-picks";
import { LevelRenderService } from "@/core/level/services/level-render";
import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { LevelWeatherService } from "@/core/level/services/level-weather";
import { LevelWeatherPlaybackService } from "@/core/level/services/level-weather-playback";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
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
    LevelViewService,
    LevelViewportService,
    LevelWeatherService,
    NativeViewportService,
    LevelResidencyService,
    LevelCameraService,
    LevelRenderService,
    LevelDrawingService,
    LevelPicksService,
    LevelWeatherPlaybackService,
    LevelCapturesService,
    // Order matters: residency follows the scene before rendering opens one through it, and the camera is placed at the
    // level's start before the level is shown.
    {
      token: NATIVE_VIEWPORT_BEHAVIORS,
      factory: (container: Container) => [
        container.get(LevelResidencyService),
        container.get(LevelCameraService),
        container.get(LevelRenderService),
        container.get(LevelDrawingService),
        container.get(LevelPicksService),
        container.get(LevelWeatherPlaybackService),
        container.get(LevelCapturesService),
      ],
    },
    LevelViewerCaptureService,
    LevelViewerCaptureResultService,
    LevelViewerObjectsService,
    LevelViewerRecordingService,
    LevelViewerScreenshotService,
    LevelViewerSnapshotService,
  ],
};
