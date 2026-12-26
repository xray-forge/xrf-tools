import { BoundAction, makeObservable, reaction } from "@wirestate/mobx";
import { EWorldCameraCommand, WorldCamera } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { ILevelGoTo, toLevelGoToViewpoint } from "@/core/level/lib/camera/level-camera-goto";
import { ILevelCameraOptions, stepLevelCameraSpeed } from "@/core/level/lib/camera/level-camera-options";
import { ILevelViewpoint } from "@/core/level/lib/camera/level-viewpoint";
import { ILevelRenderConfig } from "@/core/level/lib/render/level-render-config";
import { toLevelCameraAt } from "@/core/level/lib/render/level-render-view";
import { LevelViewService } from "@/core/level/services/level-view";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";

/**
 * Dependencies of the level render camera.
 */
export interface ILevelRenderCameraSources {
  /** Returns the viewport the camera belongs to, or null while none is attached. */
  getViewport: () => Nullable<NativeViewport>;
  /** Source of the toolbar's camera options. */
  viewService: LevelViewService;
  /** Source of the near and far planes. */
  config: ILevelRenderConfig;
  /** Returns the first viewpoint of the open level or scene. */
  toStart: () => ILevelViewpoint;
}

/**
 * Camera of a level or scene viewport, which starts at its first viewpoint and moves to requested places.
 *
 * Between those moves the viewport flies it by itself, with the toolbar's speeds and lens.
 */
export class LevelRenderCamera {
  /** Last viewpoint the camera was placed at; it may have flown on since. */
  private viewpoint: Nullable<ILevelViewpoint> = null;

  public constructor(private readonly sources: ILevelRenderCameraSources) {
    // Composed objects are not activated by the container's observable plugin.
    makeObservable(this);
  }

  /**
   * Moves the camera to a place.
   *
   * @param goTo - Place in the readout's units.
   */
  @BoundAction()
  public goTo(goTo: ILevelGoTo): void {
    this.stand(toLevelGoToViewpoint(goTo));
  }

  /**
   * Starts sending changes of the camera options to the viewport.
   *
   * @returns Disposers that stop it.
   */
  public start(): Array<() => void> {
    return [reaction(() => this.sources.viewService.cameraOptions, this.applyOptions)];
  }

  /**
   * Changes the toolbar's camera speed by wheel steps.
   *
   * @param steps - Whole steps, positive for faster.
   */
  public stepSpeed(steps: number): void {
    const options: ILevelCameraOptions = this.sources.viewService.cameraOptions;

    this.sources.viewService.setCameraOptions({ ...options, speed: stepLevelCameraSpeed(options.speed, steps) });
  }

  /**
   * Moves the camera to the first viewpoint of the open level or scene.
   */
  public standAtStart(): void {
    this.stand(this.sources.toStart());
  }

  /**
   * Clears the last viewpoint when the viewport is detached.
   */
  public release(): void {
    this.viewpoint = null;
  }

  /**
   * Sends new camera options with an unchanged viewpoint, so the camera stays where it has flown.
   */
  @BoundAction()
  private applyOptions(options: ILevelCameraOptions): void {
    this.sources.getViewport()?.setCamera(this.toCamera(this.viewpoint ?? this.sources.toStart(), options));
  }

  /**
   * Places the camera at a viewpoint and resets it there.
   *
   * The reset is needed when the viewpoint is unchanged but the camera has flown on.
   *
   * @param viewpoint - Position and target, in renderer space.
   */
  private stand(viewpoint: ILevelViewpoint): void {
    const viewport: Nullable<NativeViewport> = this.sources.getViewport();

    this.viewpoint = viewpoint;
    viewport?.setCamera(this.toCamera(viewpoint, this.sources.viewService.cameraOptions));
    viewport?.commandCamera({ kind: EWorldCameraCommand.RESET });
  }

  private toCamera(viewpoint: ILevelViewpoint, options: ILevelCameraOptions): WorldCamera {
    return toLevelCameraAt(viewpoint, options, this.sources.config);
  }
}
