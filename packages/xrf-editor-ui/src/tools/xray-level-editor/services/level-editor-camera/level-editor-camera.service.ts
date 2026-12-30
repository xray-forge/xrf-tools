import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, reaction } from "@wirestate/mobx";
import { SceneDrawDescription, SceneHelpersDescription } from "@xrf/ipc/types/xrf-editor-levels";
import { Sphere } from "@xrf/ipc/types/xrf-math";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { WorldCameraPose } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { toLevelFramedGoTo } from "@/core/level/lib/camera/level-camera-frame";
import { toLevelCameraReading } from "@/core/level/lib/camera/level-camera-reading";
import { LevelRenderCamera } from "@/core/level/lib/camera/level-render-camera";
import { toLevelStartViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { DEFAULT_LEVEL_RENDER_CONFIG } from "@/core/level/lib/render/level-render-config";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";
import {
  toLevelEditorSceneBounds,
  toLevelEditorSceneSphere,
} from "@/tools/xray-level-editor/lib/render/level-editor-render";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

/**
 * Drawing and helpers of the open scene, whose bounds the camera frames.
 */
interface ILevelEditorSceneExtent {
  drawing: Nullable<SessionSnapshot<SceneDrawDescription>>;
  helpers: Nullable<SessionSnapshot<SceneHelpersDescription>>;
}

/**
 * Fly camera of the level editor, with the toolbar's speed and lens settings.
 *
 * It starts at the origin, then frames the drawn objects once their bounds are read, or the helpers when none are
 * drawn.
 */
@Injectable()
export class LevelEditorCameraService implements INativeViewportBehavior {
  private readonly camera: LevelRenderCamera;

  private viewport: Nullable<NativeViewport> = null;
  /** Viewport host, whose camera pose gives the heading to keep when framing. */
  private host: Nullable<INativeViewportHost> = null;
  /** Session already framed, so re-read parts do not move the camera again. */
  private framed: Nullable<SessionId> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly viewService: LevelViewService = inject(LevelViewService)
  ) {
    this.camera = new LevelRenderCamera({
      config: DEFAULT_LEVEL_RENDER_CONFIG,
      getViewport: () => this.viewport,
      // A decompiled scene's camera is at the origin, so the scene is framed once its bounds are read.
      toStart: () => toLevelStartViewpoint(null),
      viewService,
    });
  }

  /**
   * Frames a renderer-space sphere, keeping the camera's heading.
   */
  public frameSphere(sphere: Sphere): void {
    const pose: Nullable<WorldCameraPose> = this.host?.camera ?? null;

    this.camera.goTo(
      toLevelFramedGoTo(
        pose ? toLevelCameraReading(pose) : null,
        toLevelEditorSceneSphere(sphere),
        this.viewService.cameraOptions.fieldOfView
      )
    );
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;
    this.host = host;

    return [
      // Resets the camera for each opened scene and each mounted view.
      reaction(
        () => this.sceneService.scene.sessionId,
        () => this.camera.standAtStart(),
        { fireImmediately: true }
      ),
      reaction(
        (): ILevelEditorSceneExtent => ({
          drawing: this.sceneService.drawing.snapshot,
          helpers: this.sceneService.helpers.snapshot,
        }),
        this.frameOnce,
        { equals: comparer.shallow, fireImmediately: true }
      ),
      ...this.camera.start(),
      host.onFlySpeed((steps: number) => this.camera.stepSpeed(steps)),
      () => this.release(),
    ];
  }

  /**
   * Forgets the camera's place, so the next mounted view frames the open scene again.
   */
  private release(): void {
    this.camera.release();
    this.framed = null;
    this.viewport = null;
    this.host = null;
  }

  /**
   * Frames a session's scene once, on its drawn objects or else its helpers.
   */
  @BoundAction()
  private frameOnce(extent: ILevelEditorSceneExtent): void {
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;
    const { drawing, helpers } = extent;
    const bounds: Nullable<VisualBounds> = toLevelEditorSceneBounds(
      drawing?.sessionId === sessionId ? drawing.value : null,
      helpers?.sessionId === sessionId ? helpers.value : null
    );

    if (!bounds || sessionId === null || sessionId === this.framed) {
      return;
    }

    this.framed = sessionId;
    this.camera.goTo(
      toLevelFramedGoTo(
        null,
        toLevelEditorSceneSphere(bounds.boundingSphere),
        this.viewService.cameraOptions.fieldOfView
      )
    );
  }
}
