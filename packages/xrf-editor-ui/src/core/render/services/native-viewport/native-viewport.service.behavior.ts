import { InjectionToken } from "@wirestate/core";
import { RenderAppliedReport, RenderFrameReport, RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { WorldCameraPose, WorldWeatherReport } from "@xrf/ipc/types/xrf-world";
import { Nullable } from "@xrf/types";

import { IRenderViewPoint } from "@/core/render/lib/frame/render-view-point";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportClick } from "@/core/render/lib/native/viewport/native-viewport-target";

/**
 * What hosts a tool's native viewport, as a behavior reaches it: what the viewport reports, its pointer's events and
 * the show it holds. `NativeViewportService` is the one host.
 */
export interface INativeViewportHost {
  /** The element the viewport fills, or null while none is attached. */
  readonly container: Nullable<HTMLElement>;
  /** What the viewport's recent frames cost; empty while none is attached. */
  readonly frame: RenderFrameReport;
  /** What the renderer draws the viewport's frames with; null until it says. */
  readonly applied: Nullable<RenderAppliedReport>;
  /** How far the viewport's scene has loaded, of whichever scene it names; null until it says. */
  readonly load: Nullable<RenderLoadReport>;
  /** Where the viewport's camera stands; null until it says. */
  readonly camera: Nullable<WorldCameraPose>;
  /** Where the viewport's weather stands; null while none plays. */
  readonly weather: Nullable<WorldWeatherReport>;
  /** Whether the element the viewport fills holds the page's focus. */
  readonly isFocused: boolean;

  /**
   * Asks the viewport to show something, handing on the scene it draws; a show that fails is held as the viewport's
   * failure, and one replaced since does neither.
   *
   * @param send - Sends the show to the viewport.
   * @param onShown - Takes the scene drawn, or null for nothing shown or no viewport attached.
   */
  show(send: (viewport: NativeViewport) => Promise<Nullable<number>>, onShown: (scene: Nullable<number>) => void): void;

  /** Shows the viewport through the page, for a behavior deferring it (`isRevealDeferred`); again does nothing. */
  reveal(): void;

  /**
   * @param listener - Called for a click on the viewport, the second of a double click aside.
   * @returns What stops calling it.
   */
  onClick(listener: (click: INativeViewportClick) => void): () => void;

  /**
   * @param listener - Called with where the pointer rests over the viewport, at most once a frame; null once it leaves
   *   or a press takes it.
   * @returns What stops calling it.
   */
  onHover(listener: (point: Nullable<IRenderViewPoint>) => void): () => void;

  /**
   * @param listener - Called with the whole speed steps the fly camera asked for, positive faster.
   * @returns What stops calling it.
   */
  onFlySpeed(listener: (steps: number) => void): () => void;
}

/**
 * One concern a tool says to its native viewport, such as what it shows or where its camera stands: attached as a view
 * attaches the viewport and stopped as the viewport goes, as Babylon.js attaches a `Behavior` to its target.
 */
export interface INativeViewportBehavior {
  /**
   * Whether it reveals the viewport itself (`INativeViewportHost.reveal`), once the viewport draws what it is for; the
   * viewport is otherwise revealed by its first frame.
   */
  readonly isRevealDeferred?: boolean;

  /**
   * Starts saying its concern to a viewport just attached.
   *
   * @param viewport - The viewport, just attached.
   * @param host - What hosts the viewport.
   * @returns What stops it: run as the viewport goes, in order, after the behaviors attached before it.
   */
  attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void>;
}

/**
 * The behaviors a tool's native viewport attaches, in the order they attach; resolved as a view attaches the viewport,
 * so a behavior may inject `NativeViewportService` itself. A tool binds each behavior and lists them here:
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
