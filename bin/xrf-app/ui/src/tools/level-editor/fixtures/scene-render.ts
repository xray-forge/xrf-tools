import { expect } from "@jest/globals";
import { waitFor } from "@testing-library/react";
import { Binding, Container } from "@wirestate/core";
import { ELevelsCommand } from "@xrf/ipc/commands/levels";
import { ERenderCommand } from "@xrf/ipc/commands/render";
import { IpcCommandMocks, listMockInvokeCalls, mockIpcCommands } from "@xrf/ipc/testing";
import { ViewportEvent } from "@xrf/ipc/types/xrf-app-render";

import { LevelResidencyService } from "@/core/level/services/level-residency";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { getMockViewportEvents } from "@/core/render/fixtures/render-viewport";
import { NATIVE_VIEWPORT_BEHAVIORS, NativeViewportService } from "@/core/render/services/native-viewport";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import {
  IMockSceneParts,
  mockScenePartResponses,
  mockSelectedSceneDescription,
} from "@/tools/level-editor/fixtures/scene.mocks";
import { LevelEditorCameraService } from "@/tools/level-editor/services/level-editor-camera";
import { LevelEditorHelpersService } from "@/tools/level-editor/services/level-editor-helpers";
import { LevelEditorObjectsService } from "@/tools/level-editor/services/level-editor-objects";
import { LevelEditorPicksService } from "@/tools/level-editor/services/level-editor-picks";
import { LevelEditorRenderService } from "@/tools/level-editor/services/level-editor-render";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/level-editor/services/level-editor-selection";

/** The viewport the mocked renderer attaches. */
export const MOCK_SCENE_VIEWPORT: number = 5;

/** The session the fixture scene is restored in. */
export const MOCK_SCENE_SESSION: string = "fixture-session";

/** What the renderer answers of a resident scene it drew whole. */
export const MOCK_CLEAN_SCENE_RESIDENT: IpcCommandMocks = {
  [ERenderCommand.DESCRIBE_FINDINGS]: { models: [], sectors: [], skipped: [] },
  [ERenderCommand.DESCRIBE_TEXTURE_LOADS]: [],
};

/** The editor's services as a test drives them, the viewport attached. */
export interface IAttachedSceneRender {
  container: Container;
  sceneService: LevelEditorSceneService;
  viewportService: NativeViewportService;
  residencyService: LevelResidencyService;
  cameraService: LevelEditorCameraService;
  picksService: LevelEditorPicksService;
}

/**
 * The editor's bindings, its viewport behaviors in the editor's order.
 */
export function mockSceneRenderBindings(): Array<Binding> {
  return [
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
  ];
}

/**
 * The fixture scene restored and provisioned as the editor does it, with its viewport attached.
 *
 * Each show answers a new scene, as the renderer starts one for every show of a viewport it alone draws.
 *
 * @param parts - What the scene's parts answer, each defaulting to the fixture's own.
 */
export async function mockAttachedSceneRender(parts: IMockSceneParts = {}): Promise<IAttachedSceneRender> {
  let scenes: number = 0;

  mockIpcCommands({
    [ELevelsCommand.RESTORE_SCENE]: mockSessionResponse(mockSelectedSceneDescription()),
    ...mockScenePartResponses(parts),
    [ERenderCommand.ATTACH_VIEWPORT]: MOCK_SCENE_VIEWPORT,
    [ELevelsCommand.SHOW_SCENE]: () => (scenes += 1),
    ...MOCK_CLEAN_SCENE_RESIDENT,
  });

  const container: Container = mockContainer(mockSceneRenderBindings());
  const sceneService: LevelEditorSceneService = container.get(LevelEditorSceneService);

  container.provision();
  await waitFor(() => expect(sceneService.drawing.value).not.toBeNull());
  await waitFor(() => expect(sceneService.helpers.value).not.toBeNull());
  await waitFor(() => expect(sceneService.objects.value).not.toBeNull());

  const viewportService: NativeViewportService = container.get(NativeViewportService);

  viewportService.attach(document.createElement("div"));
  await waitFor(() => expect(listMockInvokeCalls(ELevelsCommand.SHOW_SCENE)).toHaveLength(1));

  return {
    cameraService: container.get(LevelEditorCameraService),
    container,
    picksService: container.get(LevelEditorPicksService),
    residencyService: container.get(LevelResidencyService),
    sceneService,
    viewportService,
  };
}

/**
 * Delivers a renderer viewport event to the attached viewport's service.
 */
export function emitSceneViewportEvent(event: ViewportEvent): void {
  getMockViewportEvents().onmessage(event);
}
