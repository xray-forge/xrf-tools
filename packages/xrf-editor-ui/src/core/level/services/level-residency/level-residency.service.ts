import { Injectable } from "@wirestate/core";
import { BoundAction, Computed, reaction } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { WorldSurfaceGeometry } from "@xrf/ipc/types/xrf-world";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ILevelScene } from "@/core/level/lib/load/level-scene";
import { ILevelResident, toLevelResident } from "@/core/level/lib/render/level-resident";
import { LevelSceneReadiness } from "@/core/level/lib/render/level-scene-readiness";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";

/**
 * Service that tracks the scene shown in the tool's native viewport, whether it is revealed, and its renderer data.
 *
 * The tool's show behavior opens and shows sessions through it, and must be attached after it. State tied to one scene,
 * such as picks, is cleared through `onLeave`.
 */
@Injectable()
export class LevelResidencyService implements INativeViewportBehavior {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * Renderer data about the shown content, idle until it is fully resident.
   */
  public readonly resident: CommandOperation<ILevelResident> = new CommandOperation(this.log);

  /** Tracker of the shown scene and its reveal. */
  private readonly readiness: LevelSceneReadiness = new LevelSceneReadiness({
    onLeft: () => this.leave(),
    onResident: () => void this.describeResident(),
  });

  private viewport: Nullable<NativeViewport> = null;
  private host: Nullable<INativeViewportHost> = null;
  /** Session last opened, or null for none. */
  private openSessionId: Nullable<SessionId> = null;
  private readonly leaveListeners: Set<() => void> = new Set();

  /**
   * Whether the viewport shows the open content, which waits until everything in it is resident.
   */
  @Computed()
  public get isRevealed(): boolean {
    return this.readiness.isRevealed;
  }

  /**
   * Session last opened, or null for none.
   */
  public get sessionId(): Nullable<SessionId> {
    return this.openSessionId;
  }

  /**
   * Opens a level or scene and hides it until the scene named by `show` is fully resident.
   *
   * @param sessionId - Session to open, or null for none.
   * @param scene - Scene the session streams as now.
   * @returns Whether the caller must show it; false for a session already shown.
   */
  public open(sessionId: Nullable<SessionId>, scene: Nullable<ILevelScene>): boolean {
    this.openSessionId = sessionId;

    return this.readiness.open(sessionId, scene);
  }

  /**
   * Follows the open session to a new scene, hiding it until that scene is ready.
   *
   * @param scene - Scene the session streams as now.
   */
  @BoundAction()
  public move(scene: Nullable<ILevelScene>): void {
    this.readiness.move(scene);
  }

  /**
   * Shows the open session in the viewport and tracks the scene it is drawn as.
   *
   * @param send - Sends the show command and resolves to the scene id.
   */
  public show(send: (viewport: NativeViewport) => Promise<Nullable<number>>): void {
    this.host?.show(send, this.readiness.noteShown);
  }

  /**
   * Registers a listener for when the shown scene is dropped: another session opens, the level streams from scratch, or
   * the viewport goes.
   *
   * @param listener - Called each time.
   * @returns Function that removes the listener.
   */
  public onLeave(listener: () => void): () => void {
    this.leaveListeners.add(listener);

    return () => this.leaveListeners.delete(listener);
  }

  public attach(viewport: NativeViewport, host: INativeViewportHost): Array<() => void> {
    this.viewport = viewport;
    this.host = host;

    return [
      reaction(
        () => host.load,
        (report: Nullable<RenderLoadReport>) => {
          if (report) {
            this.readiness.noteLoad(report);
          }
        }
      ),
      () => this.release(),
    ];
  }

  /**
   * Clears the state when the viewport is detached, so a view mounted again opens its content anew.
   */
  private release(): void {
    this.readiness.release();
    this.openSessionId = null;
    this.viewport = null;
    this.host = null;
  }

  /**
   * Reads the surface geometry, texture states and findings of the resident content.
   *
   * An editor scene has no sectors and so no surface geometry. The read is cancelled when the scene is dropped.
   */
  @LatestFlow("resident")
  private *describeResident(): TFlow {
    const viewport: Nullable<NativeViewport> = this.viewport;

    if (!viewport) {
      return;
    }

    const isSectored: boolean = (this.host?.load?.sectorsTotal ?? 0) > 0;

    yield* this.resident.run({
      name: "Describe resident level",
      command: () =>
        Promise.all([
          isSectored ? viewport.measureSurfaces() : Promise.resolve<Array<WorldSurfaceGeometry>>([]),
          viewport.describeTextureLoads(),
          viewport.describeFindings(),
        ]).then(([measured, textures, findings]) => toLevelResident(measured, textures, findings)),
      failure: "Could not describe the resident level",
    });
  }

  /**
   * Clears the data of the dropped scene and notifies the listeners.
   */
  @BoundAction()
  private leave(): void {
    cancelFlow(this, "resident");
    this.resident.reset();
    this.leaveListeners.forEach((listener: () => void) => listener());
  }
}
