import { inject, Injectable } from "@wirestate/core";
import { reaction } from "@wirestate/mobx";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { WorldCameraPose } from "@xrf/ipc/types/xrf-world";
import { Maybe, Nullable } from "@xrf/types";

import { ILevelGoTo } from "@/core/level/lib/camera/level-camera-goto";
import { toLevelCameraReading } from "@/core/level/lib/camera/level-camera-reading";
import { LevelRenderCamera } from "@/core/level/lib/camera/level-render-camera";
import { toLevelStartViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { DEFAULT_LEVEL_RENDER_CONFIG } from "@/core/level/lib/render/level-render-config";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";

/**
 * The open level's fly camera, flown with the toolbar's speeds and lens: at the level's start as it opens, at a place
 * gone to, and read back into the readouts as it moves.
 */
@Injectable()
export class LevelCameraService implements INativeViewportBehavior {
  /** Where the camera stands, gone to and flown on from. */
  private readonly camera: LevelRenderCamera;

  private viewport: Nullable<NativeViewport> = null;

  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly viewportService: LevelViewportService = inject(LevelViewportService),
    viewService: LevelViewService = inject(LevelViewService)
  ) {
    this.camera = new LevelRenderCamera({
      config: DEFAULT_LEVEL_RENDER_CONFIG,
      getViewport: () => this.viewport,
      toStart: () => {
        const level: Maybe<SelectedLevelDescription> = loadService.level.value?.selected.value;

        return toLevelStartViewpoint(level?.bounds ?? null, loadService.start.value);
      },
      viewService,
    });
  }

  /**
   * Stands the camera at a place, facing the way asked.
   *
   * @param goTo - Where, as the readout states it.
   */
  public goTo(goTo: ILevelGoTo): void {
    this.camera.goTo(goTo);
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;

    return [
      // Each level opened, and each view mounted, starts from the level's start; a level read again in its session
      // keeps where the camera has flown.
      reaction(
        (): Nullable<SessionId> => this.loadService.level.value?.selected.sessionId ?? null,
        () => this.camera.standAtStart(),
        { fireImmediately: true }
      ),
      ...this.camera.start(),
      reaction(
        () => host.camera,
        (pose: Nullable<WorldCameraPose>) => {
          if (pose) {
            this.viewportService.noteCamera(toLevelCameraReading(pose));
          }
        }
      ),
      host.onFlySpeed((steps: number) => this.camera.stepSpeed(steps)),
      () => this.release(),
    ];
  }

  /** Forgets where the camera stood, with the viewport it stood in. */
  private release(): void {
    this.camera.release();
    this.viewport = null;
  }
}
