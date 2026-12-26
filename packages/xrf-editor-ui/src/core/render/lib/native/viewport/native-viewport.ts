import { Channel } from "@tauri-apps/api/core";
import { renderCommands } from "@xrf/ipc/commands/render";
import { RenderPickRequest, ViewportEvent } from "@xrf/ipc/types/xrf-editor-render";
import {
  ERenderViewportEvent,
  RenderAppliedReport,
  RenderFrameReport,
  RenderLevelHit,
  RenderLoadReport,
  RenderOverlay,
  RenderSelection,
  RenderTextureReport,
  RenderViewOptions,
  RenderViewportId,
  RenderViewportLayout,
} from "@xrf/ipc/types/xrf-renderer-contract";
import {
  EWorldCamera,
  EWorldViewportEvent,
  EWorldWeatherTransition,
  WorldCamera,
  WorldCameraCommand,
  WorldCameraPose,
  WorldInputEvent,
  WorldLevelFindings,
  WorldModelPose,
  WorldSurfaceGeometry,
  WorldToggles,
  WorldWeatherControl,
  WorldWeatherPlay,
  WorldWeatherReport,
} from "@xrf/ipc/types/xrf-world";
import { assertExhaustive, Nullable } from "@xrf/types";

import { noop } from "@/lib/callbacks/noop";

/**
 * Listener of a native viewport's events.
 */
export interface INativeViewportListener {
  /**
   * Receives the costs of the recent frames.
   */
  onFrame(report: RenderFrameReport): void;
  /**
   * Receives what the renderer draws with after resolving the request, on each change.
   */
  onApplied(report: RenderAppliedReport): void;
  /**
   * Receives the camera's pose while it moves, and once after.
   */
  onCamera(pose: WorldCameraPose): void;
  /**
   * Receives whole speed steps from the fly camera's wheel while the secondary button flies it; positive is faster.
   */
  onFlySpeed(steps: number): void;
  /**
   * Receives the scene's loading progress on each change.
   */
  onLoad(report: RenderLoadReport): void;
  /**
   * Receives the weather's state on each change, or null while none plays.
   */
  onWeather(report: Nullable<WorldWeatherReport>): void;
  /**
   * Receives the reason the viewport cannot be drawn.
   */
  onFailed(message: string): void;
  /**
   * Called when the viewport can be drawn again after a failure.
   */
  onRecovered(): void;
  /**
   * Receives the first failure of each command; later ones are not reported.
   */
  onCommandFailed(command: string, error: unknown): void;
}

/**
 * Viewport the renderer draws into this window, from its attach to its detach.
 *
 * Every call waits for the attach and keeps its order, so a camera set before the renderer answers still applies.
 */
export class NativeViewport {
  private readonly attached: Promise<Nullable<RenderViewportId>>;
  private isDisposed: boolean = false;
  /** Kind of the last camera set; the renderer starts with a fly camera. */
  private cameraKind: WorldCamera["kind"] = EWorldCamera.FLY;
  /** Commands whose failure was reported. */
  private readonly failed: Set<string> = new Set();
  private readonly listener: INativeViewportListener;

  public constructor(listener: INativeViewportListener) {
    this.listener = listener;

    const events: Channel<ViewportEvent> = new Channel<ViewportEvent>();

    events.onmessage = (event: ViewportEvent): void => {
      if (this.isDisposed) {
        return;
      }

      switch (event.kind) {
        case ERenderViewportEvent.FRAME:
          return listener.onFrame(event.report);

        case ERenderViewportEvent.APPLIED:
          return listener.onApplied(event.report);

        case EWorldViewportEvent.CAMERA:
          return listener.onCamera(event.pose);

        case EWorldViewportEvent.FLY_SPEED:
          return listener.onFlySpeed(event.steps);

        case ERenderViewportEvent.LOAD:
          return listener.onLoad(event.report);

        case EWorldViewportEvent.WEATHER:
          return listener.onWeather(event.report);

        case ERenderViewportEvent.FAILURE:
          return listener.onFailed(event.message);

        case ERenderViewportEvent.RECOVERY:
          return listener.onRecovered();

        // The editor covers no camera cut, so it ignores how far the view has caught up with one.
        case ERenderViewportEvent.SETTLE:
          return;

        default:
          assertExhaustive(event);
      }
    };

    this.attached = renderCommands.attachViewport(events).then(
      (id: RenderViewportId) => {
        // Disposed before the renderer answered, so it detaches at once.
        if (this.isDisposed) {
          void renderCommands.detachViewport(id).catch(noop);

          return null;
        }

        return id;
      },
      (error: unknown) => {
        listener.onFailed(error instanceof Error ? error.message : String(error));

        return null;
      }
    );
  }

  public setLayout(layout: RenderViewportLayout): void {
    this.call("setViewportLayout", (id: RenderViewportId) => renderCommands.setViewportLayout(id, layout));
  }

  public sendInput(event: WorldInputEvent): void {
    this.call("sendInput", (id: RenderViewportId) => renderCommands.sendInput(id, event));
  }

  public setCamera(camera: WorldCamera): void {
    this.cameraKind = camera.kind;
    this.call("setCamera", (id: RenderViewportId) => renderCommands.setCamera(id, camera));
  }

  public getCameraKind(): WorldCamera["kind"] {
    return this.cameraKind;
  }

  public commandCamera(command: WorldCameraCommand): void {
    this.call("commandCamera", (id: RenderViewportId) => renderCommands.commandCamera(id, command));
  }

  public setViewOptions(options: RenderViewOptions): void {
    this.call("setViewOptions", (id: RenderViewportId) => renderCommands.setViewOptions(id, options));
  }

  /**
   * Sets what plays in the level's world: rain, lightning and wind, campfires, ambient effects and the spawned groups
   * that stream in.
   */
  public setWorldToggles(toggles: WorldToggles): void {
    this.call("setWorldToggles", (id: RenderViewportId) => renderCommands.setWorldToggles(id, toggles));
  }

  /**
   * Replaces the helpers drawn over the frame.
   *
   * @param overlays - Helpers to draw.
   * @param scene - Scene they belong to, as a load report names it, whose first frame shows them; null draws them at
   *   once.
   */
  public setOverlays(overlays: Array<RenderOverlay>, scene: Nullable<number> = null): void {
    this.call("setOverlays", (id: RenderViewportId) => renderCommands.setOverlays(id, overlays, scene));
  }

  public setSelection(selection: Nullable<RenderSelection>): void {
    this.call("setSelection", (id: RenderViewportId) => renderCommands.setSelection(id, selection));
  }

  public playWeather(play: WorldWeatherPlay, transition: EWorldWeatherTransition): void {
    this.call("playWeather", (id: RenderViewportId) => renderCommands.playWeather(id, play, transition));
  }

  public setWeatherControl(control: WorldWeatherControl): void {
    this.call("setWeatherControl", (id: RenderViewportId) => renderCommands.setWeatherControl(id, control));
  }

  /**
   * Continues the weather from another time.
   *
   * @param time - Seconds since midnight.
   */
  public seekWeather(time: number): void {
    this.call("seekWeather", (id: RenderViewportId) => renderCommands.seekWeather(id, time));
  }

  /**
   * Plays a weather effect over the cycle, from the clock's time.
   *
   * @param name - Effect to play, or null to end the one playing.
   */
  public playWeatherEffect(name: Nullable<string>): void {
    this.call("playWeatherEffect", (id: RenderViewportId) => renderCommands.playWeatherEffect(id, name));
  }

  /**
   * Plays an ambient effect of the weather near the camera at once, ending the one playing; none plays indoors.
   */
  public playAmbientEffect(): void {
    this.call("playAmbientEffect", (id: RenderViewportId) => renderCommands.playAmbientEffect(id));
  }

  /**
   * Makes the viewport's scene the one heard, from its camera; every other scene plays on silently.
   */
  public listen(): void {
    this.call("listenViewport", (id: RenderViewportId) => renderCommands.listenViewport(id));
  }

  /**
   * Finds what the viewport's level draws under a point.
   *
   * @param request - Point in CSS pixels from the viewport's top left corner, and whether to pick through glass.
   * @returns The hit, or null for nothing, a viewport not attached or a failed pick.
   */
  public pick(request: RenderPickRequest): Promise<Nullable<RenderLevelHit>> {
    return this.ask("pick", (id: RenderViewportId) => renderCommands.pick(id, request), null).catch(() => null);
  }

  /**
   * Counts what each shader table entry of the level draws across the resident sectors.
   *
   * @returns Every entry that draws something; empty when not attached. Rejects when the measure fails.
   */
  public measureSurfaces(): Promise<Array<WorldSurfaceGeometry>> {
    return this.ask("measureSurfaces", (id: RenderViewportId) => renderCommands.measureSurfaces(id), []);
  }

  /**
   * Describes what the level could not draw as it asks to be drawn.
   *
   * @returns Findings; empty when not attached. Rejects when the command fails.
   */
  public describeFindings(): Promise<WorldLevelFindings> {
    return this.ask("describeFindings", (id: RenderViewportId) => renderCommands.describeFindings(id), {
      models: [],
      sectors: [],
      skipped: [],
    });
  }

  /**
   * Finds the bounding sphere of a spawned object, in renderer space.
   *
   * @param object - Index of the object among the level's spawned objects.
   * @returns Centre, then radius. Null until its model is drawn, when not attached or when the command fails.
   */
  public async locateSpawnObject(object: number): Promise<Nullable<[number, number, number, number]>> {
    const sphere = await this.ask(
      "locateSpawnObject",
      (id: RenderViewportId) => renderCommands.locateSpawnObject(id, object),
      null
    ).catch(() => null);

    return sphere ? [sphere[0] ?? 0, sphere[1] ?? 0, sphere[2] ?? 0, sphere[3] ?? 0] : null;
  }

  /**
   * Describes the state of every texture the level samples.
   *
   * @returns Reference and state of each texture; empty when not attached. Rejects when the command fails.
   */
  public describeTextureLoads(): Promise<Array<RenderTextureReport>> {
    return this.ask("describeTextureLoads", (id: RenderViewportId) => renderCommands.describeTextureLoads(id), []);
  }

  /**
   * Sends a domain's command about this viewport, once it is attached.
   *
   * The renderer knows no domain, so each domain has its own commands, such as showing its document or capturing it.
   *
   * @param command - Name a failure is reported under.
   * @param send - Sends the command to the attached viewport.
   * @param detached - Answer when the viewport is not attached or was disposed.
   * @returns The command's answer. Rejects when the command fails.
   */
  public async ask<T>(command: string, send: (id: RenderViewportId) => Promise<T>, detached: T): Promise<T> {
    const id: Nullable<RenderViewportId> = await this.attached;

    if (id === null || this.isDisposed) {
      return detached;
    }

    try {
      return await send(id);
    } catch (error: unknown) {
      this.noteFailure(command, error);

      throw error;
    }
  }

  /**
   * Sets the pose of the viewport's skinned models.
   */
  public poseModel(pose: WorldModelPose): void {
    this.call("poseModel", (id: RenderViewportId) => renderCommands.poseModel(id, pose));
  }

  /**
   * Stops drawing. The renderer releases its GPU a few seconds after the last viewport.
   */
  public dispose(): void {
    if (this.isDisposed) {
      return;
    }

    this.isDisposed = true;
    void this.attached.then((id: Nullable<RenderViewportId>) => {
      if (id !== null) {
        return renderCommands.detachViewport(id).catch(noop);
      }
    });
  }

  /**
   * Sends a command once the viewport is attached, reporting its failure instead of throwing.
   *
   * @param command - Name a failure is reported under.
   * @param send - Sends the command to the attached viewport.
   */
  private call(command: string, send: (id: RenderViewportId) => Promise<void>): void {
    void this.attached.then((id: Nullable<RenderViewportId>) => {
      if (id !== null && !this.isDisposed) {
        return send(id).catch((error: unknown) => this.noteFailure(command, error));
      }
    });
  }

  /**
   * Reports a command's first failure. Nothing is reported once disposed, when failures are expected.
   */
  private noteFailure(command: string, error: unknown): void {
    if (this.isDisposed || this.failed.has(command)) {
      return;
    }

    this.failed.add(command);
    this.listener.onCommandFailed(command, error);
  }
}
