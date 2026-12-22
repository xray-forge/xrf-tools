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
 * Hosts a tool's native viewport, as WPF's `HwndHost` hosts a native window in a page: attached where a view hands it
 * an element and let go when the view or the tool goes, it holds what the viewport reports and tells its pointer's
 * events. What is said to the viewport is its behaviors' (`NATIVE_VIEWPORT_BEHAVIORS`), attached with it in the order
 * the tool binds them. It retains the renderer while its tool is open, so the GPU is started before a view asks and
 * stays started between views.
 */
@Injectable()
export class NativeViewportService implements IRenderSurfaceHost, INativeViewportHost {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** What the viewport's recent frames cost, for the readouts; empty while none is attached. */
  @RefObservable()
  public frame: RenderFrameReport = EMPTY_RENDER_FRAME_REPORT;

  /** What the renderer draws the viewport's frames with, as it resolved what it was asked; null until it says. */
  @RefObservable()
  public applied: Nullable<RenderAppliedReport> = null;

  /**
   * How far the viewport's scene has loaded, of whichever scene it names; null until it says, and again from each show
   * asked, so what was shown before reports nothing of what is shown next.
   */
  @RefObservable()
  public load: Nullable<RenderLoadReport> = null;

  /** Where the viewport's camera stands, while it moves and once after; null until it says. */
  @RefObservable()
  public camera: Nullable<WorldCameraPose> = null;

  /** Where the viewport's weather stands; null while none plays. */
  @RefObservable()
  public weather: Nullable<WorldWeatherReport> = null;

  /** Whether the element the viewport fills holds the page's focus, so the keyboard flies its camera. */
  @RefObservable()
  public isFocused: boolean = false;

  /** Why the viewport cannot be drawn, or null while it draws: kept until a view is attached again. */
  @RefObservable()
  private drawFailure: Nullable<string> = null;

  /** Why what was last asked to be shown is not, or null: kept until another show is asked. */
  @RefObservable()
  private showFailure: Nullable<string> = null;

  private viewport: Nullable<NativeViewport> = null;
  private element: Nullable<HTMLElement> = null;
  private target: Nullable<NativeViewportTarget> = null;
  private readonly retain: NativeRendererRetain = new NativeRendererRetain(this.log);
  /** What stops each listener and behavior of the attached viewport, run in the order they started. */
  private readonly stops: Array<() => void> = [];
  /** Shows asked, so one replaced since neither hands its scene on nor fails. */
  private showing: number = 0;

  private readonly clickListeners: Set<(click: INativeViewportClick) => void> = new Set();
  private readonly hoverListeners: Set<(point: Nullable<IRenderViewPoint>) => void> = new Set();
  private readonly flySpeedListeners: Set<(steps: number) => void> = new Set();

  // Resolved on attach, not on construction, since a behavior may inject this service.
  public constructor(
    private readonly getBehaviors: () => ReadonlyArray<INativeViewportBehavior> = inject(NATIVE_VIEWPORT_BEHAVIORS, {
      lazy: true,
    })
  ) {}

  /** Why the viewport draws nothing it was asked to, or null while it does: it cannot be drawn, or the show failed. */
  @Computed()
  public get failure(): Nullable<string> {
    return this.drawFailure ?? this.showFailure;
  }

  /** The element the viewport fills, or null while none is attached. */
  public get container(): Nullable<HTMLElement> {
    return this.element;
  }

  /**
   * Draws a native viewport under an element and attaches the tool's behaviors to it.
   *
   * @param container - The element the viewport fills.
   */
  public attach(container: HTMLElement): void {
    this.detach();

    runInAction(() => {
      this.drawFailure = null;
      this.showFailure = null;
    });

    const behaviors: ReadonlyArray<INativeViewportBehavior> = this.getBehaviors();
    // A viewport reports only frames it drew, so by its first the window holds the page's backdrop.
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

  /** Stops the behaviors, stops drawing and closes the element's hole. */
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

  /** Retains the renderer as the tool opens, before any view asks for the viewport. */
  @OnProvision()
  public retainRenderer(): void {
    this.retain.take();
  }

  /** Lets the renderer go as the tool is left. */
  @OnDeprovision()
  public releaseRenderer(): void {
    this.retain.release();
  }

  /**
   * Asks the viewport to show something, handing on the scene it draws; a show that fails is held as the failure, and
   * one replaced since does neither.
   *
   * @param send - Sends the show to the viewport.
   * @param onShown - Takes the scene drawn, or null for nothing shown or no viewport attached.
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
   * Shows the viewport through the page once it has drawn, taking off the page's backgrounds over it. Calling it again
   * does nothing.
   */
  public reveal(): void {
    this.target?.openHole();
  }

  /**
   * @param listener - Called for a click on the viewport, the second of a double click aside, with where it landed and
   *   the keys held with it.
   * @returns What stops calling it.
   */
  public onClick(listener: (click: INativeViewportClick) => void): () => void {
    return this.listen(this.clickListeners, listener);
  }

  /**
   * @param listener - Called with where the pointer rests over the viewport, at most once a frame, in css pixels from
   *   its top left corner; null once it leaves or a press takes it.
   * @returns What stops calling it.
   */
  public onHover(listener: (point: Nullable<IRenderViewPoint>) => void): () => void {
    return this.listen(this.hoverListeners, listener);
  }

  /**
   * @param listener - Called with the whole speed steps the fly camera asked for, positive faster, its wheel turned
   *   while the secondary button flies it; the speed is the listener's to change.
   * @returns What stops calling it.
   */
  public onFlySpeed(listener: (steps: number) => void): () => void {
    return this.listen(this.flySpeedListeners, listener);
  }

  private listen<T>(listeners: Set<(value: T) => void>, listener: (value: T) => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
  }

  /** Follows whether `container` holds the page's focus, which it no longer does once let go. */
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
