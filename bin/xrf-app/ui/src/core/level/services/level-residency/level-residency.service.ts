import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed, reaction } from "@wirestate/mobx";
import { cancelFlow, LatestFlow, TFlow } from "@xrf/flow";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { WorldSurfaceGeometry } from "@xrf/ipc/types/xrf-world";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { ILevelScene } from "@/core/level/lib/load/level-scene";
import { ILevelResident, toLevelResident } from "@/core/level/lib/render/level-resident";
import { LevelSceneReadiness } from "@/core/level/lib/render/level-scene-readiness";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { CommandOperation } from "@/core/operations/lib/command-operation";
import { NativeViewport } from "@/core/render/lib/native/viewport/native-viewport";
import { INativeViewportBehavior, INativeViewportHost } from "@/core/render/services/native-viewport";

/**
 * Which renderer scene of the tool's native viewport shows the open level or editor scene, whether it is revealed, and
 * what the renderer says of it once resident whole. The tool's show behavior opens and shows through it, attached after
 * it; whatever names the scene shown alone (picks, hovers) is let go with it through `onLeave`.
 */
@Injectable()
export class LevelResidencyService implements INativeViewportBehavior {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /**
   * What the renderer says of what is shown once it is resident whole: idle until then, and failed with why where it
   * could not say, which the panels show.
   */
  public readonly resident: CommandOperation<ILevelResident> = new CommandOperation(this.log);

  /** Which renderer scene shows what is open, and whether it is revealed. */
  private readonly readiness: LevelSceneReadiness = new LevelSceneReadiness({
    onLeft: () => this.leave(),
    onResident: () => void this.describeResident(),
  });

  private viewport: Nullable<NativeViewport> = null;
  private host: Nullable<INativeViewportHost> = null;
  /** The session last opened, whose scene every pick and description names. */
  private openSessionId: Nullable<SessionId> = null;
  private readonly leaveListeners: Set<() => void> = new Set();

  public constructor(private readonly viewportService: LevelViewportService = inject(LevelViewportService)) {}

  /**
   * Whether the viewport shows what is open: not until a frame has been drawn with everything it opens with, so it never
   * assembles in front of whoever opened it.
   */
  @Computed()
  public get isRevealed(): boolean {
    return this.readiness.isRevealed;
  }

  /** The session last opened, or null for none. */
  public get sessionId(): Nullable<SessionId> {
    return this.openSessionId;
  }

  /**
   * Opens a session's level or scene, concealed until the scene `show` names is resident whole.
   *
   * @param sessionId - The session, or null for nothing open.
   * @param scene - The scene that session streams as now, whose next move is the one followed.
   * @returns Whether it opened anew, which the caller then shows; false for the session shown already.
   */
  public open(sessionId: Nullable<SessionId>, scene: Nullable<ILevelScene>): boolean {
    this.openSessionId = sessionId;

    if (!this.readiness.open(sessionId, scene)) {
      return false;
    }

    // What opens anew is loaded from nothing read.
    this.viewportService.noteLoad(null);

    return true;
  }

  /**
   * Follows what is shown into the scene the backend streams it as afresh, concealed until that scene is ready.
   *
   * @param scene - The scene the open session streams as now.
   */
  @BoundAction()
  public move(scene: Nullable<ILevelScene>): void {
    this.readiness.move(scene);
  }

  /**
   * Asks the viewport to show what was opened, following the scene it is drawn as.
   *
   * @param send - Sends the show to the viewport.
   */
  public show(send: (viewport: NativeViewport) => Promise<Nullable<number>>): void {
    this.host?.show(send, this.readiness.noteShown);
  }

  /**
   * @param listener - Called as the scene shown is let go: another opened, the level streamed afresh, or the viewport
   *   gone.
   * @returns What stops calling it.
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
            this.viewportService.noteLoad(report);
            this.readiness.noteLoad(report);
          }
        }
      ),
      () => this.release(),
    ];
  }

  /** Forgets what was shown, with the viewport that showed it: a view mounted again opens it anew. */
  private release(): void {
    this.readiness.release();
    this.openSessionId = null;
    this.viewport = null;
    this.host = null;
  }

  /**
   * Asks what each shader table entry draws, what each texture came to and what could not be drawn, once resident whole;
   * an editor scene has no sectors, so no surfaces. The scene shown let go meanwhile cancels it.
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

  /** Lets go of what was asked of the scene shown, which names it alone. */
  @BoundAction()
  private leave(): void {
    cancelFlow(this, "resident");
    this.resident.reset();
    this.leaveListeners.forEach((listener: () => void) => listener());
  }
}
