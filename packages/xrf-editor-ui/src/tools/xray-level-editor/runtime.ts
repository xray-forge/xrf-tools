import { Container } from "@wirestate/core";

import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { IContainerDefinition } from "@/lib/container/container-definition";
import { LevelEditorCameraService } from "@/tools/xray-level-editor/services/level-editor-camera";
import { LevelEditorHelpersService } from "@/tools/xray-level-editor/services/level-editor-helpers";
import { LevelEditorObjectsService } from "@/tools/xray-level-editor/services/level-editor-objects";
import { LevelEditorPicksService } from "@/tools/xray-level-editor/services/level-editor-picks";
import { LevelEditorRenderService } from "@/tools/xray-level-editor/services/level-editor-render";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/xray-level-editor/services/level-editor-selection";

export { XrayLevelEditorTool as Component } from "./XrayLevelEditorTool";

export const container: IContainerDefinition = {
  bindings: [
    LevelEditorSceneService,
    LevelEditorSelectionService,
    LevelEditorHelpersService,
    LevelViewService,
    NativeViewportService,
    LevelResidencyService,
    LevelEditorRenderService,
    LevelEditorCameraService,
    LevelEditorPicksService,
    // The residency service must attach before the render service, which shows scenes through it.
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
