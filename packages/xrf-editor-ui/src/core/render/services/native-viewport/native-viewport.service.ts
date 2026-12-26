import { inject, Injectable, OnDeactivation, OnDeprovision, OnProvision } from "@wirestate/core";
import { Computed, RefObservable, runInAction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { RenderAppliedReport, RenderFrameReport, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldCameraPose, WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { EMPTY_RENDER_FRAME_REPORT } from "@/core/render/lib/native/contract/native-frame-report";
import { NativeRendererRetain } from "@/core/render/lib/native/viewport/native-renderer-retain";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { followListening } from "@/core/render/lib/native/viewport/native-viewport-listening";
import { INativeViewportClick, NativeViewportTarget } from "@/core/render/lib/native/viewport/native-viewport-target";
import { IRenderSurfaceHost } from "@/core/render/lib/surface/render-surface-host";
import {
  INativeViewportBehavior,
  INativeViewportHost,
  NATIVE_VIEWPORT_BEHAVIORS,
} from "@/core/render/services/native-viewport/native-viewport.service.behavior";

/**
 * Host of a tool's native viewport, as WPF's `HwndHost` hosts a native window in a page.
 *
 * It keeps the viewport's reports and passes on its pointer events. The tool's behaviors (`NATIVE_VIEWPORT_BEHAVIORS`)
 * control the viewport and attach with it, in binding order.
 *
 * It retains the renderer while the tool is open, so the GPU starts before a view attaches and stays started between
 * views.
 */
@Injectable()
export class NativeViewportService implements IRenderSurfaceHost, INativeViewportHost {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Costs of the recent frames; empty while no viewport is attached. */
  @RefObservable()
  public frame: RenderFrameReport = EMPTY_RENDER_FRAME_REPORT;

  /** Features the renderer draws with after resolving the request, or null until reported. */
  @RefObservable()
  public applied: Nullable<RenderAppliedReport> = null;

  /**
   * Loading progress of the scene it names, or null until reported.
   *
   * Each show clears it, so the last scene's progress never shows for the next one.
   */
  @RefObservable()
  public load: Nullable<RenderLoadReport> = null;

  /** Pose of the camera, reported while it moves and once after, or null until then. */
  @RefObservable()
  public camera: Nullable<WorldCameraPose> = null;

  /** State of the weather, or null while none plays. */
  @RefObservable()
  public weather: Nullable<WorldWeatherReport> = null;

  /** Whether the viewport's element has the page's focus, so the keyboard flies its camera. */
  @RefObservable()
  public isFocused: boolean = false;

  /** Reason the viewport cannot be drawn, or null; cleared on recovery and on the next attach. */
  @RefObservable()
  private drawFailure: Nullable<string> = null;

  /** Reason the last show failed, or null; cleared by the next show or attach. */
  @RefObservable()
  private showFailure: Nullable<string> = null;

  private viewport: Nullable<NativeViewport> = null;
  private element: Nullable<HTMLElement> = null;
  private target: Nullable<NativeViewportTarget> = null;
  private readonly retain: NativeRendererRetain = new NativeRendererRetain(this.log);
  /** Callbacks that stop the attached viewport's listeners and behaviors, in the order they started. */
  private readonly stops: Array<() => void> = [];
  /** Number of the latest show, so a replaced one is ignored. */
  private showing: number = 0;

  private readonly clickListeners: Set<(click: INativeViewportClick) => void> = new Set();
  private readonly hoverListeners: Set<(point: Nullable<IRenderViewPoint>) => void> = new Set();
  private readonly flySpeedListeners: Set<(steps: number) => void> = new Set();

  // Resolved on attach, since a behavior may inject this service.
  public constructor(
    private readonly getBehaviors: () => ReadonlyArray<INativeViewportBehavior> = inject(NATIVE_VIEWPORT_BEHAVIORS, {
      lazy: true,
    })
  ) {}

  /**
   * Reason the viewport draws nothing it was asked to, or null: it cannot be drawn, or the show failed.
   */
  @Computed()
  public get failure(): Nullable<string> {
    return this.drawFailure ?? this.showFailure;
  }

  /**
   * Element the viewport fills, or null while none is attached.
   */
  public get container(): Nullable<HTMLElement> {
    return this.element;
  }

  /**
   * Attaches a native viewport under an element, with the tool's behaviors, in place of the previous one.
   *
   * @param container - Element the viewport fills.
   */
  public attach(container: HTMLElement): void {
    this.detach();

    runInAction(() => {
      this.drawFailure = null;
      this.showFailure = null;
    });

    const behaviors: ReadonlyArray<INativeViewportBehavior> = this.getBehaviors();
    // A viewport reports only drawn frames, so by the first one the window has the page's backdrop.
    const isRevealedByAnyFrame: boolean = !behaviors.some(
      (behavior: INativeViewportBehavior) => behavior.isRevealDeferred
    );
    const viewport: NativeViewport = new NativeViewport({
      onApplied: (report: RenderAppliedReport): void => {
        runInAction(() => {
          this.applied = report;
        });
      },
      onCamera: (pose: WorldCameraPose): void => {
        runInAction(() => {
          this.camera = pose;
        });
      },
      onCommandFailed: (command: string, error: unknown): void => {
        this.log.warn("A native viewport command failed:", command, error);
      },
      onFailed: (message: string): void => this.fail(message),
      onFlySpeed: (steps: number): void => this.flySpeedListeners.forEach((listener) => listener(steps)),
      onFrame: (report: RenderFrameReport): void => {
        if (isRevealedByAnyFrame) {
          this.reveal();
        }

        runInAction(() => {
          this.frame = report;
        });
      },
      onRecovered: (): void => {
        runInAction(() => {
          this.drawFailure = null;
        });
      },
      onLoad: (report: RenderLoadReport): void => {
        runInAction(() => {
          this.load = report;
        });
      },
      onWeather: (report: Nullable<WorldWeatherReport>): void => {
        runInAction(() => {
          this.weather = report;
        });
      },
    });

    this.viewport = viewport;
    this.element = container;
    this.target = new NativeViewportTarget(container, viewport, {
      onClick: (click: INativeViewportClick) => this.clickListeners.forEach((listener) => listener(click)),
      onHover: (point: Nullable<IRenderViewPoint>) => this.hoverListeners.forEach((listener) => listener(point)),
    });
    this.stops.push(
      followListening(viewport, container),
      this.followFocus(container),
      ...behaviors.flatMap((behavior: INativeViewportBehavior) => behavior.attach(viewport, this))
    );
  }

  /**
   * Stops the behaviors and the drawing, and closes the hole through the page.
   */
  public detach(): void {
    this.showing += 1;
    this.stops.splice(0).forEach((stop: () => void) => stop());
    this.target?.dispose();
    this.target = null;
    this.viewport?.dispose();
    this.viewport = null;
    this.element = null;

    runInAction(() => {
      this.frame = EMPTY_RENDER_FRAME_REPORT;
      this.applied = null;
      this.load = null;
      this.camera = null;
      this.weather = null;
    });
  }

  @OnDeactivation()
  public dispose(): void {
    this.detach();
  }

  /**
   * Retains the renderer as the tool opens, before any view attaches.
   */
  @OnProvision()
  public retainRenderer(): void {
    this.retain.take();
  }

  /**
   * Releases the renderer as the tool closes.
   */
  @OnDeprovision()
  public releaseRenderer(): void {
    this.retain.release();
  }

  /**
   * Shows something in the viewport.
   *
   * A failed show becomes the viewport's failure. A show replaced by a later one is ignored.
   *
   * @param send - Sends the show to the viewport.
   * @param onShown - Receives the scene drawn, or null when nothing is shown. Not called while no viewport is attached.
   */
  public show(
    send: (viewport: NativeViewport) => Promise<Nullable<number>>,
    onShown: (scene: Nullable<number>) => void
  ): void {
    const showing: number = ++this.showing;

    runInAction(() => {
      this.showFailure = null;
      this.load = null;
    });

    if (!this.viewport) {
      return;
    }

    send(this.viewport).then(
      (scene: Nullable<number>) => {
        if (showing === this.showing) {
          onShown(scene);
        }
      },
      (error: unknown) => {
        if (showing === this.showing) {
          const message: string = transformError(error).message;

          this.log.error("The native viewport cannot show what it was asked:", message);

          runInAction(() => {
            this.showFailure = message;
          });
        }
      }
    );
  }

  /**
   * Reveals the viewport through the page by clearing the backgrounds over it; later calls do nothing.
   */
  public reveal(): void {
    this.target?.openHole();
  }

  /**
   * Adds a listener of clicks on the viewport.
   *
   * @param listener - Called for each click but the second of a double click, with its position and held keys.
   * @returns Removes the listener.
   */
  public onClick(listener: (click: INativeViewportClick) => void): () => void {
    return this.listen(this.clickListeners, listener);
  }

  /**
   * Adds a listener of the pointer's hover position.
   *
   * @param listener - Called at most once a frame, in CSS pixels from the viewport's top left corner. Receives null
   *   once the pointer leaves or a press starts.
   * @returns Removes the listener.
   */
  public onHover(listener: (point: Nullable<IRenderViewPoint>) => void): () => void {
    return this.listen(this.hoverListeners, listener);
  }

  /**
   * Adds a listener of the fly camera's speed steps, from its wheel while the secondary button flies it.
   *
   * @param listener - Called with whole steps, positive for faster; it changes the speed itself.
   * @returns Removes the listener.
   */
  public onFlySpeed(listener: (steps: number) => void): () => void {
    return this.listen(this.flySpeedListeners, listener);
  }

  private listen<T>(listeners: Set<(value: T) => void>, listener: (value: T) => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
  }

  /**
   * Tracks whether an element has the page's focus.
   *
   * @param container - Element the viewport fills.
   * @returns Stops tracking and clears `isFocused`.
   */
  private followFocus(container: HTMLElement): () => void {
    const onFocus = (): void => this.noteFocused(true);
    const onBlur = (): void => this.noteFocused(false);

    container.addEventListener("focus", onFocus);
    container.addEventListener("blur", onBlur);

    return () => {
      container.removeEventListener("focus", onFocus);
      container.removeEventListener("blur", onBlur);
      this.noteFocused(false);
    };
  }

  private noteFocused(isFocused: boolean): void {
    runInAction(() => {
      this.isFocused = isFocused;
    });
  }

  private fail(message: string): void {
    this.log.error("The native viewport cannot be drawn:", message);

    runInAction(() => {
      this.drawFailure = message;
    });
  }
}
