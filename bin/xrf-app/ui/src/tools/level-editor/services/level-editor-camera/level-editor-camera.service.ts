import { inject, Injectable } from "@wirestate/core";
import { BoundAction, comparer, reaction } from "@wirestate/mobx";
import { SceneDrawDescription, SceneHelpersDescription } from "@xrf/ipc/types/xrf-app-levels";
import { Sphere } from "@xrf/ipc/types/xrf-math";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { VisualBounds } from "@xrf/ipc/types/xrf-visual";
import { WorldCameraPose } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { toLevelFramedGoTo } from "@/core/level/lib/camera/level-camera-frame";
import { toLevelCameraReading } from "@/core/level/lib/camera/level-camera-reading";
import { toLevelStartViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { DEFAULT_LEVEL_RENDER_CONFIG } from "@/core/level/lib/render/level-render-config";
import { LevelRenderCamera } from "@/core/level/services/level-render/level-render.service.camera";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";
import {
  toLevelEditorSceneBounds,
  toLevelEditorSceneSphere,
} from "@/tools/level-editor/lib/render/level-editor-render";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";

/** The open scene's drawing and helpers parts as last read, which the camera is framed by. */
interface ILevelEditorSceneExtent {
  drawing: Nullable<SessionSnapshot<SceneDrawDescription>>;
  helpers: Nullable<SessionSnapshot<SceneHelpersDescription>>;
}

/**
 * The editor's fly camera, flown with the toolbar's speeds and lens: at the origin as a scene opens, then framed once on
 * its drawn objects, or its helpers where it draws none, and on one object as asked.
 */
@Injectable()
export class LevelEditorCameraService implements INativeViewportBehavior {
  private readonly camera: LevelRenderCamera;

  private viewport: Nullable<NativeViewport> = null;
  /** What hosts the viewport, whose camera pose framing keeps the heading of. */
  private host: Nullable<INativeViewportHost> = null;
  /** The session the camera was framed on, so a scene is framed once however often its parts are read. */
  private framed: Nullable<SessionId> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    private readonly viewService: LevelViewService = inject(LevelViewService)
  ) {
    this.camera = new LevelRenderCamera(
      { getViewport: () => this.viewport },
      {
        config: DEFAULT_LEVEL_RENDER_CONFIG,
        // A decompiled scene's camera stands at the origin, so the scene is framed once its extent is read.
        toStart: () => toLevelStartViewpoint(null),
        viewService,
      }
    );
  }

  /**
   * Frames a renderer-space sphere, keeping the camera's heading, as `F` frames the selection.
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
      // Each scene opened, and each view mounted, starts from the camera's start.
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

  /** Forgets where the camera stood, so a view mounted again frames the open scene as a first mount does. */
  private release(): void {
    this.camera.release();
    this.framed = null;
    this.viewport = null;
    this.host = null;
  }

  /**
   * Frames a session's scene once, on its drawn objects or else its helpers. Later re-reads leave the camera where it
   * has flown.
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
