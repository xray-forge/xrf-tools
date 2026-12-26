import { InjectionToken } from "@wirestate/core";
import { RenderAppliedReport, RenderFrameReport, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldCameraPose, WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportClick } from "@/core/render/lib/native/viewport/native-viewport-target";

/**
 * Host of a tool's native viewport, as a behavior sees it: the viewport's reports, pointer events and current show.
 */
export interface INativeViewportHost {
  /** Element the viewport fills, or null while none is attached. */
  readonly container: Nullable<HTMLElement>;
  /** Costs of the recent frames; empty while no viewport is attached. */
  readonly frame: RenderFrameReport;
  /** Features the renderer draws with, or null until reported. */
  readonly applied: Nullable<RenderAppliedReport>;
  /** Loading progress of the scene it names, or null until reported. */
  readonly load: Nullable<RenderLoadReport>;
  /** Pose of the camera, or null until reported. */
  readonly camera: Nullable<WorldCameraPose>;
  /** State of the weather, or null while none plays. */
  readonly weather: Nullable<WorldWeatherReport>;
  /** Whether the viewport's element has the page's focus. */
  readonly isFocused: boolean;

  /**
   * Shows something in the viewport.
   *
   * A failed show becomes the viewport's failure. A show replaced by a later one is ignored.
   *
   * @param send - Sends the show to the viewport.
   * @param onShown - Receives the scene drawn, or null when nothing is shown. Not called while no viewport is attached.
   */
  show(send: (viewport: NativeViewport) => Promise<Nullable<number>>, onShown: (scene: Nullable<number>) => void): void;

  /**
   * Reveals the viewport through the page, for a behavior with `isRevealDeferred`; later calls do nothing.
   */
  reveal(): void;

  /**
   * Adds a listener of clicks on the viewport.
   *
   * @param listener - Called for each click but the second of a double click.
   * @returns Removes the listener.
   */
  onClick(listener: (click: INativeViewportClick) => void): () => void;

  /**
   * Adds a listener of the pointer's hover position.
   *
   * @param listener - Called at most once a frame, with null once the pointer leaves or a press starts.
   * @returns Removes the listener.
   */
  onHover(listener: (point: Nullable<IRenderViewPoint>) => void): () => void;

  /**
   * Adds a listener of the fly camera's speed steps.
   *
   * @param listener - Called with whole steps; positive is faster.
   * @returns Removes the listener.
   */
  onFlySpeed(listener: (steps: number) => void): () => void;
}

/**
 * One concern of a tool's native viewport, such as its content or its camera.
 *
 * It attaches with the viewport and stops with it, as a Babylon.js `Behavior` does with its target.
 */
export interface INativeViewportBehavior {
  /**
   * Whether the behavior reveals the viewport itself (`INativeViewportHost.reveal`), once its content is drawn.
   * Otherwise the first frame reveals it.
   */
  readonly isRevealDeferred?: boolean;

  /**
   * Starts the behavior on a viewport.
   *
   * @param viewport - Viewport just attached.
   * @param host - Host of the viewport.
   * @returns Callbacks that stop the behavior, run in order as the viewport goes, after those of earlier behaviors.
   */
  attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void>;
}

/**
 * Behaviors of a tool's native viewport, in the order they attach.
 *
 * They are resolved when a view attaches the viewport, so a behavior may inject `NativeViewportService`. A tool binds
 * each behavior and lists them here:
 *
 * ```ts
 * NativeViewportService,
 * TextureRenderService,
 * { token: NATIVE_VIEWPORT_BEHAVIORS, factory: (container: Container) => [container.get(TextureRenderService)] },
 * ```
 */
export const NATIVE_VIEWPORT_BEHAVIORS: InjectionToken<ReadonlyArray<INativeViewportBehavior>> = new InjectionToken<
  ReadonlyArray<INativeViewportBehavior>
>("NATIVE_VIEWPORT_BEHAVIORS");
