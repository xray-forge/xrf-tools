import { BoundAction, makeObservable, RefObservable } from "@wirestate/mobx";
import { RenderLoadReport } from "@xrf/ipc/types/xrf-renderer-contract";
import { Nullable } from "@xrf/types";

import { ILevelScene } from "@/core/level/lib/load/level-scene";

/**
 * Callbacks for the owner of a level's viewport.
 */
export interface ILevelSceneReadinessHooks {
  /** Called when the shown scene is dropped: another level opens, the level streams again, or the viewport goes. */
  onLeft: () => void;
  /** Called once per scene, when it is fully resident and revealed. */
  onResident: () => void;
}

/**
 * Tracker of the scene that shows the open level, and of whether it is revealed.
 *
 * A level is revealed only once its scene is fully resident. When the backend streams the level again as a new scene in
 * the same session, the level is hidden until that scene is ready.
 *
 * Load reports name their scene, and reports of other scenes are ignored.
 */
export class LevelSceneReadiness {
  /** Whether the open level is fully resident and shown. */
  @RefObservable()
  public isRevealed: boolean = false;

  /** Session of the open level. */
  private sessionId: Nullable<string> = null;
  /** Scene of the open level, or null until the renderer names it. */
  private scene: Nullable<number> = null;
  /** Previous scene while the level moves to a new one, or null. */
  private followed: Nullable<number> = null;
  /** Last known streamed scene of the open level, used to detect the next move. */
  private shownScene: Nullable<ILevelScene> = null;
  /** Last load report, for any scene. */
  private loaded: Nullable<RenderLoadReport> = null;

  /**
   * @param hooks - Callbacks of the owner.
   */
  public constructor(private readonly hooks: ILevelSceneReadinessHooks) {
    // Composed objects are not activated by the container's observable plugin.
    makeObservable(this);
  }

  /**
   * Opens a level and hides it until its scene, named through `noteShown`, is fully resident.
   *
   * A session that is already shown stays as it is; its new scenes arrive through `move`.
   *
   * @param sessionId - Session of the level, or null for none.
   * @param scene - Scene the session streams as now.
   * @returns Whether the owner must show the level; false for a session already shown.
   */
  @BoundAction()
  public open(sessionId: Nullable<string>, scene: Nullable<ILevelScene>): boolean {
    if (sessionId !== null && this.isShowing(sessionId)) {
      return false;
    }

    this.hooks.onLeft();
    this.sessionId = sessionId;
    this.shownScene = scene;
    this.scene = null;
    this.followed = null;
    this.isRevealed = false;

    return true;
  }

  /**
   * Sets the scene the renderer opened the level as.
   *
   * @param scene - Scene id, or null when nothing is shown.
   */
  @BoundAction()
  public noteShown(scene: Nullable<number>): void {
    this.scene = scene;
    this.revealWhenReady();
  }

  /**
   * Follows the open level to a new scene of its session, hiding it until that scene is ready.
   *
   * The scene of another session, or the one already known, is ignored.
   *
   * @param scene - Scene the open level streams as now.
   */
  @BoundAction()
  public move(scene: Nullable<ILevelScene>): void {
    if (!scene || scene === this.shownScene || !this.isShowing(scene.sessionId)) {
      return;
    }

    this.hooks.onLeft();
    this.shownScene = scene;
    this.followed = this.scene ?? this.followed;
    this.scene = null;
    this.isRevealed = false;

    // The renderer may have reported the new scene before this call.
    if (this.loaded) {
      this.noteLoad(this.loaded);
    }
  }

  /**
   * Stores a load report and reveals the level when its scene is ready.
   *
   * @param report - Load report of the scene the viewport draws.
   */
  @BoundAction()
  public noteLoad(report: RenderLoadReport): void {
    this.loaded = report;

    // The first report of another scene names the one the level moved to.
    if (this.followed !== null && report.scene !== this.followed) {
      this.scene = report.scene;
    }

    this.revealWhenReady();
  }

  /**
   * Clears the state when the viewport is detached.
   */
  @BoundAction()
  public release(): void {
    this.hooks.onLeft();
    this.sessionId = null;
    this.shownScene = null;
    this.scene = null;
    this.followed = null;
    this.loaded = null;
    this.isRevealed = false;
  }

  /**
   * Returns whether a session is already shown, or is moving to a new scene.
   */
  private isShowing(sessionId: string): boolean {
    return this.sessionId === sessionId && (this.scene !== null || this.followed !== null);
  }

  /**
   * Reveals the level once its scene is fully resident.
   *
   * A revealed scene stays revealed, regardless of later reports.
   */
  private revealWhenReady(): void {
    const report: Nullable<RenderLoadReport> = this.loaded;

    if (
      !this.isRevealed &&
      report?.isReady &&
      this.sessionId !== null &&
      this.scene !== null &&
      report.scene === this.scene
    ) {
      this.isRevealed = true;
      this.followed = null;
      this.hooks.onResident();
    }
  }
}
