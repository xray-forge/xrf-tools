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
 * The open level's fly camera, flown with the toolbar's speeds and lens: at the level's start as it opens, at a place
 * gone to, and read back for the readouts as it moves.
 */
@Injectable()
export class LevelCameraService implements INativeViewportBehavior {
  /** Where the camera stands, gone to and flown on from. */
  private readonly camera: LevelRenderCamera;

  private viewport: Nullable<NativeViewport> = null;

  /**
   * @param loadService - The open level, whose start the camera stands at.
   * @param nativeViewportService - Where the viewport's camera stands, read back as it moves.
   * @param viewService - The toolbar's speeds and lens.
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

  /** Where the camera is and where it faces, in the level's own coordinates; null until the viewport says. */
  @Computed()
  public get reading(): Nullable<ILevelCamera> {
    const pose: Nullable<WorldCameraPose> = this.nativeViewportService.camera;

    return pose ? toLevelCameraReading(pose) : null;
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
