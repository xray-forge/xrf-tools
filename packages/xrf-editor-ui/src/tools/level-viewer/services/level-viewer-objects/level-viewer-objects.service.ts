import { inject, Injectable } from "@wirestate/core";
import { call, LatestFlow, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { LevelObject } from "@xrf/ipc/types/xrf-level-presentation";
import { LevelSpawnObjectDetails } from "@xrf/ipc/types/xrf-level-source";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { KeybindCommand } from "@/core/commands";
import {
  CLEAR_LEVEL_SELECTION_KEYBIND_COMMAND,
  FRAME_LEVEL_SELECTION_KEYBIND_COMMAND,
  HIDE_LEVEL_SELECTION_KEYBIND_COMMAND,
  ISOLATE_LEVEL_SELECTION_KEYBIND_COMMAND,
  REVEAL_LEVEL_OBJECTS_KEYBIND_COMMAND,
  TOGGLE_LEVEL_HELPERS_KEYBIND_COMMAND,
} from "@/core/level/commands";
import { toLevelFramedGoTo } from "@/core/level/lib/camera/level-camera-frame";
import { getLevelObjectKind, getLevelSpawnIndex } from "@/core/level/lib/objects/level-object-kinds";
import {
  ILevelObjectSphere,
  toLevelObjectSphere,
  toLevelObjectsSphere,
} from "@/core/level/lib/objects/level-object-sphere";
import { LevelCameraService } from "@/core/level/services/level-camera";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelPicksService } from "@/core/level/services/level-picks";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { NativeViewportService } from "@/core/render/services/native-viewport";

/**
 * Service for the selected level objects: it reads their details, frames them with the camera and hides objects.
 *
 * It binds the viewer's keys for the selection and the helpers, which the core `LevelViewportService` and
 * `LevelViewService` leave to each tool.
 */
@Injectable()
export class LevelViewerObjectsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Backend details of the spawned object in the Inspector, read when it is shown. */
  public readonly details: CommandOperation<LevelSpawnObjectDetails> = new CommandOperation(this.log);

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly cameraService: LevelCameraService = inject(LevelCameraService),
    private readonly picksService: LevelPicksService = inject(LevelPicksService),
    private readonly viewService: LevelViewService = inject(LevelViewService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService)
  ) {}

  /**
   * Session of the open level, or null for none.
   */
  private get sessionId(): Nullable<string> {
    return this.loadService.level.value?.selected.sessionId ?? null;
  }

  /**
   * Reads the details of a spawned object of the open level and drops the answer for an earlier one.
   *
   * @param index - Index among the level's spawned objects, or null to clear the details.
   */
  @LatestFlow()
  public *describe(index: Nullable<number>): TFlow {
    const sessionId: Nullable<string> = this.sessionId;

    this.details.reset();

    if (sessionId === null || index === null) {
      return;
    }

    yield* this.details.run({
      name: "Describe spawned object",
      subject: String(index),
      command: () => levelsCommands.describeSpawnObject(sessionId, index).then(({ value }) => value),
      failure: "Could not describe the spawned object",
    });
  }

  /**
   * Moves the camera to frame level objects.
   *
   * A drawn object is framed by the sphere of its model, which the renderer reports. A volume is framed by its shapes,
   * a patrol path by its points, and any other object by a metre around its place.
   *
   * @param objects - Objects to frame.
   */
  @LatestFlow()
  public *goTo(objects: ReadonlyArray<LevelObject>): TFlow {
    const sessionId: Nullable<string> = this.sessionId;
    const spheres: Array<ILevelObjectSphere> = [];

    for (const object of objects) {
      const index: Nullable<number> = getLevelSpawnIndex(object.id);
      const drawn: Nullable<[number, number, number, number]> =
        index !== null && getLevelObjectKind(object.kind).isDrawn
          ? yield* call(this.picksService.locateSpawnObject(index))
          : null;

      spheres.push(toLevelObjectSphere(object, drawn));
    }

    const sphere: Nullable<ILevelObjectSphere> = toLevelObjectsSphere(spheres);

    // Another level was opened while the renderer answered, so the camera must not move.
    if (!sphere || this.sessionId !== sessionId) {
      return;
    }

    this.cameraService.goTo(
      toLevelFramedGoTo(this.cameraService.reading, sphere, this.viewService.cameraOptions.fieldOfView)
    );
  }

  /**
   * Moves the camera to frame the selection, like Unreal's `F`.
   */
  @KeybindCommand(FRAME_LEVEL_SELECTION_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerObjectsService) => service.viewportService.selected.length > 0,
  })
  public frameSelection(): void {
    void this.goTo(this.viewportService.selected);
  }

  /**
   * Hides every object of the open level except the selection.
   */
  @KeybindCommand(ISOLATE_LEVEL_SELECTION_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerObjectsService) =>
      service.viewportService.selected.length > 0 && service.loadService.objects !== null,
  })
  public isolateSelection(): void {
    this.viewportService.isolateSelected(this.loadService.objects?.objects ?? []);
  }

  /**
   * Clears the selection on `Escape` over the scene; a panel's field or a popover keeps its own `Escape`.
   */
  @KeybindCommand(CLEAR_LEVEL_SELECTION_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerObjectsService) =>
      service.nativeViewportService.isFocused && service.viewportService.picked !== null,
  })
  public clearSelection(): void {
    this.viewportService.clearPicked();
  }

  /**
   * Hides the selected objects, which stay selected.
   */
  @KeybindCommand(HIDE_LEVEL_SELECTION_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerObjectsService) => service.viewportService.selected.length > 0,
  })
  public hideSelection(): void {
    this.viewportService.hideSelected();
  }

  /**
   * Shows every hidden object again.
   */
  @KeybindCommand(REVEAL_LEVEL_OBJECTS_KEYBIND_COMMAND, {
    isEnabled: (service: LevelViewerObjectsService) => service.viewportService.hidden.length > 0,
  })
  public revealObjects(): void {
    this.viewportService.revealAll();
  }

  /**
   * Shows or hides the helpers of all objects, like `G`, and keeps the choice of each kind.
   */
  @KeybindCommand(TOGGLE_LEVEL_HELPERS_KEYBIND_COMMAND)
  public toggleHelpers(): void {
    this.viewService.toggleHelpers();
  }
}
