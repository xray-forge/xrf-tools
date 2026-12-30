import { EventBus, inject, Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult, RefObservable } from "@wirestate/mobx";
import { call, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SessionPartResource } from "@xrf/ipc/session";
import {
  SCENE_BINARY_TOOLS_PART,
  SCENE_DRAW_PART,
  SCENE_HELPERS_PART,
  SCENE_OBJECTS_PART,
  SceneBinaryToolsDescription,
  SceneDrawDescription,
  SceneHelpersDescription,
  SceneObjectsOutline,
  SceneOpenRequest,
  SceneSource,
  SelectedSceneDescription,
} from "@xrf/ipc/types/xrf-editor-levels";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/**
 * Opens a Level Editor scene read-only and reads each part the editor shows as a separate resource.
 */
@Injectable()
export class LevelEditorSceneService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Outline of the scene's objects; `LevelEditorSelectionService` reads the selected one whole. */
  public readonly objects: SessionPartResource<SceneObjectsOutline>;

  /** Counts of the scene's AI map, detail objects and wall marks. */
  public readonly binaryTools: SessionPartResource<SceneBinaryToolsDescription>;

  /**
   * Bounds of the drawn objects, and the scene objects whose library object is missing or unreadable.
   *
   * Model and texture failures come from `LevelResidencyService.resident`.
   */
  public readonly drawing: SessionPartResource<SceneDrawDescription>;

  /** Bounds of the helpers and the helper count of each tool. */
  public readonly helpers: SessionPartResource<SceneHelpersDescription>;

  /**
   * Open scene, read again when its session derives it anew.
   *
   * A failed open or close still clears the previous scene, so the editor shows the failure.
   */
  public readonly scene: SessionRootResource<SelectedSceneDescription> = new SessionRootResource(this.log, {
    subject: "scene",
    close: levelsCommands.closeScene,
    restore: levelsCommands.restoreScene,
    follow: { reread: levelsCommands.restoreScene },
    isLetGoOnFailure: true,
    adopted: (selected: SessionSnapshot<SelectedSceneDescription>) => this.attachParts(selected.sessionId),
  });

  /** Last open request, for a retry. */
  private request: Nullable<SceneOpenRequest> = null;

  /** Scene being opened, or null. */
  @RefObservable()
  public opening: Nullable<SceneSource> = null;

  /** Number of the latest open, so an earlier one does not clear its name. */
  private openings: number = 0;

  public constructor(eventBus: EventBus = inject(EventBus)) {
    this.objects = new SessionPartResource(eventBus, [SCENE_OBJECTS_PART], levelsCommands.describeSceneObjects);
    this.binaryTools = new SessionPartResource(
      eventBus,
      [SCENE_BINARY_TOOLS_PART],
      levelsCommands.describeSceneBinaryTools
    );
    this.drawing = new SessionPartResource(eventBus, [SCENE_DRAW_PART], levelsCommands.describeSceneDraw);
    this.helpers = new SessionPartResource(eventBus, [SCENE_HELPERS_PART], levelsCommands.describeSceneHelpers);
  }

  /**
   * Whether the scene's sources changed since it was read; it stays as opened until read again.
   */
  @Computed()
  public get isStale(): boolean {
    return this.scene.isStale;
  }

  /**
   * Restores the scene the backend still has open.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await this.restore();
  }

  /**
   * Restores the backend's scene and its parts, unless a user action has replaced the restore.
   */
  @BoundAction()
  public restore(): Promise<void> {
    return flowResult(this.scene.restore());
  }

  /**
   * Opens a scene, then reads its parts.
   *
   * A failed open closes the previous scene, so the editor shows the failure.
   */
  @BoundAction()
  public async open(request: SceneOpenRequest): Promise<void> {
    const opening: number = ++this.openings;

    this.request = request;
    this.opening = request.source;

    try {
      const isOpened: Maybe<boolean> = await flowResult(
        this.scene.open(request.source.path, levelsCommands.openScene, request)
      );

      // A superseded open returns undefined and leaves the parts to the later one.
      if (isOpened === false) {
        this.detachParts();
      }
    } finally {
      // A later open keeps its own name.
      this.forgetOpening(opening);
    }
  }

  /**
   * Retries the last open, or the restore when nothing was opened.
   */
  public async retry(): Promise<void> {
    if (this.request) {
      await this.open(this.request);
    } else {
      await this.restore();
    }
  }

  /**
   * Closes the open scene, unless a newer one replaces it.
   *
   * The view is cleared even when the backend fails to close the scene, which then stays owned for the next close.
   */
  @BoundAction()
  public async close(): Promise<void> {
    const isClosed: Maybe<boolean> = await flowResult(this.scene.close());

    // Undefined means superseded, so the later open decides the parts.
    if (isClosed !== undefined) {
      this.detachParts();
    }
  }

  @BoundAction()
  private forgetOpening(opening: number): void {
    if (opening === this.openings) {
      this.opening = null;
    }
  }

  /**
   * Reads the parts of an adopted session in parallel, each with its own result and error.
   *
   * The previous scene's parts are cleared first, so parts of two scenes never show together.
   */
  private *attachParts(sessionId: SessionId): TFlow {
    yield* call(
      Promise.all([
        this.objects.attach(sessionId),
        this.binaryTools.attach(sessionId),
        this.drawing.attach(sessionId),
        this.helpers.attach(sessionId),
      ])
    );
  }

  @BoundAction()
  private detachParts(): void {
    this.objects.detach();
    this.binaryTools.detach();
    this.drawing.detach();
    this.helpers.detach();
  }
}
