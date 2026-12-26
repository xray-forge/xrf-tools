import { inject, Injectable } from "@wirestate/core";
import { Computed, reaction } from "@wirestate/mobx";
import { SelectedLevelDescription } from "@xrf/ipc/types/xrf-level-source";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { WorldCameraPose } from "@xrf/ipc/types/xrf-world";
import { Maybe, Nullable } from "@xrf/types";

import { ILevelCamera } from "@/core/level/lib/camera/level-camera";
import { ILevelGoTo } from "@/core/level/lib/camera/level-camera-goto";
import { toLevelCameraReading } from "@/core/level/lib/camera/level-camera-reading";
import { LevelRenderCamera } from "@/core/level/lib/camera/level-render-camera";
import { toLevelStartViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { DEFAULT_LEVEL_RENDER_CONFIG } from "@/core/level/lib/render/level-render-config";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import {
  INativeViewportBehavior,
  INativeViewportHost,
  NativeViewportService,
} from "@/core/render/services/native-viewport";

/**
 * Service for the open level's fly camera: its start, moves to a place, and the reading for the readouts.
 */
@Injectable()
export class LevelCameraService implements INativeViewportBehavior {
  /** Camera of the attached viewport. */
  private readonly camera: LevelRenderCamera;

  private viewport: Nullable<NativeViewport> = null;

  /**
   * @param loadService - Source of the open level and its start.
   * @param nativeViewportService - Source of the camera's reported pose.
   * @param viewService - Source of the camera options.
   */
  public constructor(
    private readonly loadService: LevelLoadService = inject(LevelLoadService),
    private readonly nativeViewportService: NativeViewportService = inject(NativeViewportService),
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
   * Camera position and facing in the level's own coordinates, or null before the viewport reports.
   */
  @Computed()
  public get reading(): Nullable<ILevelCamera> {
    const pose: Nullable<WorldCameraPose> = this.nativeViewportService.camera;

    return pose ? toLevelCameraReading(pose) : null;
  }

  /**
   * Moves the camera to a place.
   *
   * @param goTo - Place in the readout's units.
   */
  public goTo(goTo: ILevelGoTo): void {
    this.camera.goTo(goTo);
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;

    return [
      // A new session or a newly mounted view starts at the level's start. A level read again in its session keeps the
      // camera's place.
      reaction(
        (): Nullable<SessionId> => this.loadService.level.value?.selected.sessionId ?? null,
        () => this.camera.standAtStart(),
        { fireImmediately: true }
      ),
      ...this.camera.start(),
      host.onFlySpeed((steps: number) => this.camera.stepSpeed(steps)),
      () => this.release(),
    ];
  }

  /**
   * Clears the camera's place when the viewport is detached.
   */
  private release(): void {
    this.camera.release();
    this.viewport = null;
  }
}
