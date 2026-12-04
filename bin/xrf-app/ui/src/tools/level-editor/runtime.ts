import { Container } from "@wirestate/core";

import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { LevelEditorCameraService } from "@/tools/level-editor/services/level-editor-camera";
import { LevelEditorHelpersService } from "@/tools/level-editor/services/level-editor-helpers";
import { LevelEditorObjectsService } from "@/tools/level-editor/services/level-editor-objects";
import { LevelEditorPicksService } from "@/tools/level-editor/services/level-editor-picks";
import { LevelEditorRenderService } from "@/tools/level-editor/services/level-editor-render";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/level-editor/services/level-editor-selection";

export { LevelEditorTool as Component } from "./LevelEditorTool";

export const container: IContainerDefinition = {
  bindings: [
    LevelEditorSceneService,
    LevelEditorSelectionService,
    LevelEditorHelpersService,
    LevelViewService,
    LevelViewportService,
    NativeViewportService,
    LevelResidencyService,
    LevelEditorRenderService,
    LevelEditorCameraService,
    LevelEditorPicksService,
    // The residency follows the scene shown before the show opens one through it.
    {
      token: NATIVE_VIEWPORT_BEHAVIORS,
      factory: (container: Container) => [
        container.get(LevelResidencyService),
        container.get(LevelEditorRenderService),
        container.get(LevelEditorCameraService),
        container.get(LevelEditorPicksService),
      ],
    },
    LevelEditorObjectsService,
  ],
};
