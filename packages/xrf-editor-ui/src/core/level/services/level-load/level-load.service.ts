import { EventBus, inject, Injectable, OnProvision } from "@wirestate/core";
import { BoundAction, Computed, flowResult, reaction, RefObservable } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { call, TFlow } from "@xrf/flow";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { isSessionMovedPast, SessionPartResource } from "@xrf/ipc/session";
import { SessionChange } from "@xrf/ipc/types/xrf-editor-core";
import { LevelOpenRequest } from "@xrf/ipc/types/xrf-editor-levels";
import { LevelObjectsDescription } from "@xrf/ipc/types/xrf-level-presentation";
import {
  LEVEL_MAP_PART,
  LEVEL_PLACEMENTS_PART,
  LEVEL_SPAWN_PART,
  LEVEL_START_PART,
  LEVEL_SURFACES_PART,
  LEVEL_TEXTURES_PART,
  LevelMapDescription,
  LevelSource,
  LevelStart,
  LevelTextureReference,
  SelectedLevelDescription,
} from "@xrf/ipc/types/xrf-level-source";
import { XraySurfaceDescriptor } from "@xrf/ipc/types/xrf-material-xray-import";
import { SessionId, SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { XrayRevision } from "@xrf/ipc/types/xrf-vfs";
import { Logger } from "@xrf/logging";
import { Maybe, Nullable } from "@xrf/types";

import { ILevelScene } from "@/core/level/lib/load/level-scene";
import { describeLevelSource } from "@/core/level/lib/source/level-source";
import { EMPTY_LEVEL_SPAWN_REPORT, ILevelSpawnReport } from "@/core/level/lib/spawn/level-spawn-report";
import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/**
 * Open level, as its session holds it.
 */
export interface IOpenLevel {
  selected: SessionSnapshot<SelectedLevelDescription>;
}

/**
 * Service that opens a compiled level and holds the parts of it that the page shows.
 *
 * Each part is a resource with its own reads. The renderer reads and draws the rest of the level by itself.
 */
@Injectable()
export class LevelLoadService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Start of the open level, or null when it names none. */
  public readonly start: SessionPartResource<Nullable<LevelStart>>;

  /** Placement of the level's map, or null when its config has none. */
  public readonly levelMap: SessionPartResource<Nullable<LevelMapDescription>>;

  /** Shader table of the open level, indexed by shader id. */
  public readonly surfaces: SessionPartResource<Array<XraySurfaceDescriptor>>;

  /** Texture references of the open level's surfaces, with the files they resolve to. */
  public readonly textures: SessionPartResource<Array<LevelTextureReference>>;

  /** Objects placed in the open level. */
  public readonly levelObjects: SessionPartResource<LevelObjectsDescription>;

  /**
   * Open level, read again after its session derives it anew.
   *
   * A level that fails to open or close is dropped, so the viewer shows the failure instead of the previous level.
   */
  public readonly selection: SessionRootResource<SelectedLevelDescription> = new SessionRootResource(this.log, {
    subject: "level",
    close: levelsCommands.closeLevel,
    restore: levelsCommands.restoreLevel,
    follow: { reread: levelsCommands.restoreLevel, heard: (change: SessionChange) => this.noteScene(change) },
    isLetGoOnFailure: true,
    adopting: (selected: SessionSnapshot<SelectedLevelDescription>) => this.meet(selected),
    adopted: (selected: SessionSnapshot<SelectedLevelDescription>) => this.attachParts(selected.sessionId),
  });

  /** Last open request, repeated by `retry`. */
  private request: Nullable<LevelOpenRequest> = null;

  /** Source of the level being opened, or null. */
  @RefObservable()
  public opening: Nullable<LevelSource> = null;

  /** Number of the latest open, so an earlier one does not clear its `opening`. */
  private openings: number = 0;

  /**
   * Streamed scene of the last adopted level, renewed each time the backend streams the level from scratch.
   *
   * The backend does so when the level is derived anew, or when the data its sectors are drawn from changes.
   */
  @RefObservable()
  private streamed: Nullable<ILevelScene> = null;

  public constructor(eventBus: EventBus = inject(EventBus)) {
    this.start = new SessionPartResource(eventBus, [LEVEL_START_PART], levelsCommands.describeStart);
    this.levelMap = new SessionPartResource(eventBus, [LEVEL_MAP_PART], levelsCommands.describeLevelMap);
    this.surfaces = new SessionPartResource(eventBus, [LEVEL_SURFACES_PART], levelsCommands.describeSurfaces);
    this.textures = new SessionPartResource(eventBus, [LEVEL_TEXTURES_PART], levelsCommands.describeTextures);
    this.levelObjects = new SessionPartResource(
      eventBus,
      [LEVEL_SPAWN_PART, LEVEL_PLACEMENTS_PART],
      levelsCommands.describeObjects
    );
  }

  /**
   * Open level with its loading state and failure.
   */
  @Computed()
  public get level(): AsyncState<IOpenLevel> {
    return this.selection.mapSnapshot((selected: SessionSnapshot<SelectedLevelDescription>) => ({ selected }));
  }

  /**
   * Streamed scene of the open level, or null while none is open.
   */
  @Computed()
  public get scene(): Nullable<ILevelScene> {
    return this.streamed?.sessionId === this.selection.sessionId ? this.streamed : null;
  }

  /**
   * Whether the level's source changed since it was read.
   */
  @Computed()
  public get isStale(): boolean {
    return this.selection.isStale;
  }

  /**
   * Objects of the open level, or null before they are listed and after a failed read.
   */
  @Computed()
  public get objects(): Nullable<LevelObjectsDescription> {
    return this.levelObjects.error ? null : this.levelObjects.value;
  }

  /**
   * Result of listing the level's objects.
   */
  @Computed()
  public get spawnReport(): ILevelSpawnReport {
    const { error, value } = this.levelObjects;

    if (error) {
      return { ...EMPTY_LEVEL_SPAWN_REPORT, failure: error.message, isListed: true };
    }

    return value
      ? { failure: null, isListed: true, objects: value.objects.length, visuals: value.visuals.length }
      : EMPTY_LEVEL_SPAWN_REPORT;
  }

  /**
   * Revision the objects were listed at, or null before that.
   */
  @Computed()
  public get objectsRevision(): Nullable<XrayRevision> {
    return this.levelObjects.snapshot?.revision ?? null;
  }

  /**
   * Restores the level the backend still has open.
   */
  @OnProvision()
  public async onProvision(): Promise<void> {
    await this.restore();
  }

  /**
   * Restores the level the backend holds, unless a user action has started meanwhile.
   */
  @BoundAction()
  public restore(): Promise<void> {
    return flowResult(this.selection.restore());
  }

  /**
   * Opens a level.
   *
   * Its start is read before it shows, and the other parts after. A failure also closes the previous level, so the
   * viewer shows the failure.
   *
   * @param request - Level to open, its search roots, and how the game's configs are read.
   */
  @BoundAction()
  public async open(request: LevelOpenRequest): Promise<void> {
    const opening: number = ++this.openings;

    this.request = request;
    this.opening = request.source;

    try {
      const isOpened: Maybe<boolean> = await flowResult(
        this.selection.open(describeLevelSource(request.source), levelsCommands.openLevel, request)
      );

      // False means failed; a superseded open returns nothing, and the later one decides about the parts.
      if (isOpened === false) {
        this.detachParts();
      }
    } finally {
      // Has no effect when a later open has set its own `opening`.
      this.forgetOpening(opening);
    }
  }

  /**
   * Repeats the last open request.
   */
  public async retry(): Promise<void> {
    if (this.request) {
      await this.open(this.request);
    }
  }

  /**
   * Closes the open level, unless a later open replaced it.
   *
   * The view is cleared even when the backend fails to close the level, which stays owned for the next close.
   */
  @BoundAction()
  public async close(): Promise<void> {
    const isClosed: Maybe<boolean> = await flowResult(this.selection.close());

    // A superseded close returns nothing, and the later open decides about the parts.
    if (isClosed !== undefined) {
      this.detachParts();
    }
  }

  /**
   * Cancels pending work and releases the level at once, for a view that closes while its tool stays open.
   */
  @BoundAction()
  public clear(): void {
    this.selection.release();
    this.detachParts();
  }

  /**
   * Calls a listener with the open level, now and each time it changes.
   *
   * @param listener - Receives the open level, or null for none.
   * @returns Function that stops the calls.
   */
  public followLevel(listener: (selected: Nullable<SessionSnapshot<SelectedLevelDescription>>) => void): () => void {
    return reaction(() => this.level.value?.selected ?? null, listener, { fireImmediately: true });
  }

  /**
   * Calls a listener each time the open level's streamed scene changes.
   *
   * @param listener - Receives the new scene, or null for none.
   * @returns Function that stops the calls.
   */
  public followScene(listener: (scene: Nullable<ILevelScene>) => void): () => void {
    return reaction(() => this.scene, listener);
  }

  @BoundAction()
  private forgetOpening(opening: number): void {
    if (opening === this.openings) {
      this.opening = null;
    }
  }

  /**
   * Reads the level's start before it shows, then sets its scene and clears the parts of the previous level.
   *
   * Clearing them at once keeps one level's parts from showing beside another's.
   *
   * @param selected - Level from an open or a restore.
   */
  private *meet(selected: SessionSnapshot<SelectedLevelDescription>): TFlow {
    yield* call(this.start.attach(selected.sessionId));

    this.streamed = { revision: selected.revision, sessionId: selected.sessionId };
    this.levelMap.detach();
    this.surfaces.detach();
    this.textures.detach();
    this.levelObjects.detach();
  }

  /**
   * Renews the scene for a newer change that makes the backend stream the level from scratch.
   */
  @BoundAction()
  private noteScene(change: SessionChange): void {
    if (this.streamed && change.isViewRenewed && isSessionMovedPast(this.streamed, change)) {
      this.streamed = { revision: change.revision, sessionId: change.sessionId };
    }
  }

  /**
   * Reads the other parts of an adopted level in parallel; a failure is reported by the part's resource.
   */
  private *attachParts(sessionId: SessionId): TFlow {
    yield* call(
      Promise.all([
        this.levelMap.attach(sessionId),
        this.surfaces.attach(sessionId),
        this.textures.attach(sessionId),
        this.levelObjects.attach(sessionId),
      ])
    );
  }

  @BoundAction()
  private detachParts(): void {
    this.start.detach();
    this.levelMap.detach();
    this.surfaces.detach();
    this.textures.detach();
    this.levelObjects.detach();
  }
}
