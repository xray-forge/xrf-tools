import { inject, Injectable } from "@wirestate/core";
import { transformError } from "@xrf/errors";
import { call, LatestFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SceneObjectId } from "@xrf/ipc/types/xrf-editor-levels";
import { Sphere } from "@xrf/ipc/types/xrf-math";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import { FRAME_LEVEL_SELECTION_KEYBIND_COMMAND } from "@/core/level/commands";
import { LevelEditorCameraService } from "@/tools/xray-level-editor/services/level-editor-camera";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";
import { LevelEditorSelectionService } from "@/tools/xray-level-editor/services/level-editor-selection";

/**
 * Selects and frames scene objects, using the bounds the backend reports.
 */
@Injectable()
export class LevelEditorObjectsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly selectionService: LevelEditorSelectionService = inject(LevelEditorSelectionService),
    private readonly cameraService: LevelEditorCameraService = inject(LevelEditorCameraService)
  ) {}

  /**
   * Frames an object of the open scene by the sphere of its model or helper.
   *
   * An object that draws nothing, such as a sector or a group, leaves the camera in place.
   */
  @LatestFlow()
  public *goTo(id: SceneObjectId): TFlow {
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;

    if (sessionId === null) {
      return;
    }

    const sphere: Nullable<Sphere> = yield* call(
      levelsCommands.locateSceneObject(sessionId, id).then(
        ({ value }) => value,
        (error: unknown) => {
          this.log.warn("The scene object is not framed:", transformError(error).message);

          return null;
        }
      )
    );

    // Another scene may have opened during the request.
    if (sphere && this.sceneService.scene.sessionId === sessionId) {
      this.cameraService.frameSphere(sphere);
    }
  }

  /**
   * Selects and frames an object of the open scene.
   */
  public focus(id: SceneObjectId): void {
    this.selectionService.select(id);
    void this.goTo(id);
  }

  /**
   * Frames the selected object.
   */
  @KeybindCommand(FRAME_LEVEL_SELECTION_KEYBIND_COMMAND, {
    isEnabled: (service: LevelEditorObjectsService) => service.selectionService.selectedId !== null,
  })
  public frameSelection(): void {
    const id: Nullable<SceneObjectId> = this.selectionService.selectedId;

    if (id) {
      void this.goTo(id);
    }
  }
}
