import { EventBus, inject, Injectable, OnDeprovision, OnProvision } from "@wirestate/core";
import { BoundAction, comparer, Computed, Observable, reaction, RefObservable } from "@wirestate/mobx";
import { levelsCommands } from "@xrf/ipc/commands/levels";
import { SessionPartResource } from "@xrf/ipc/session";
import {
  SCENE_OBJECTS_PART,
  SceneObjectDescription,
  SceneObjectId,
  SceneObjectOutline,
  SceneObjectsOutline,
} from "@xrf/ipc/types/xrf-editor-levels";
import { SessionId } from "@xrf/ipc/types/xrf-session";
import { Nullable } from "@xrf/types";

import { findSceneObject } from "@/tools/xray-level-editor/lib/tools/scene-objects";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

/**
 * Selected object, with the session it belongs to.
 */
interface ILevelEditorSelection {
  sessionId: SessionId;
  id: SceneObjectId;
}

/**
 * Hidden objects, with the session they belong to.
 */
interface ILevelEditorHidden {
  sessionId: SessionId;
  ids: ReadonlyArray<SceneObjectId>;
}

function isSameObject(first: SceneObjectId, second: SceneObjectId): boolean {
  return first.tool === second.tool && first.index === second.index;
}

/**
 * Selected, hovered and hidden objects of the open scene, with the full description of the selected one.
 *
 * Selection and hiding belong to a session, so opening another scene drops them. The selection also ends when a new
 * outline lacks the object. The description is read separately from the outline, and again after a commit that changes
 * the scene's objects.
 */
@Injectable()
export class LevelEditorSelectionService {
  /** Object under the pointer while helpers are drawn, whose helper is lifted; null for none. */
  @RefObservable()
  public hovered: Nullable<SceneObjectId> = null;

  @Observable()
  private selection: Nullable<ILevelEditorSelection> = null;

  @RefObservable()
  private hiding: Nullable<ILevelEditorHidden> = null;

  /** Full description of the selected object, for the Inspector. */
  public readonly description: SessionPartResource<Nullable<SceneObjectDescription>, SceneObjectId>;

  private stopFollowing: Nullable<() => void> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    eventBus: EventBus = inject(EventBus)
  ) {
    this.description = new SessionPartResource(eventBus, [SCENE_OBJECTS_PART], levelsCommands.describeSceneObject);
  }

  @OnProvision()
  public onProvision(): void {
    this.stopFollowing?.();
    this.stopFollowing = reaction(() => this.target, this.describe, {
      equals: comparer.structural,
      fireImmediately: true,
    });
  }

  @OnDeprovision()
  public onDeprovision(): void {
    this.stopFollowing?.();
    this.stopFollowing = null;
    this.describe(null);
  }

  /**
   * Selected object from the open scene's outline, or null.
   */
  @Computed()
  public get selected(): Nullable<SceneObjectOutline> {
    const selection: Nullable<ILevelEditorSelection> = this.selection;
    const objects: Nullable<SceneObjectsOutline> = this.sceneService.objects.value;

    if (
      !selection ||
      !objects ||
      selection.sessionId !== this.sceneService.scene.sessionId ||
      selection.sessionId !== this.sceneService.objects.snapshot?.sessionId
    ) {
      return null;
    }

    return findSceneObject(objects.tools, selection.id);
  }

  @Computed()
  public get selectedId(): Nullable<SceneObjectId> {
    return this.selected ? (this.selection?.id ?? null) : null;
  }

  /**
   * Hidden objects of the open scene, in the order they were hidden.
   */
  @Computed()
  public get hidden(): ReadonlyArray<SceneObjectId> {
    const hiding: Nullable<ILevelEditorHidden> = this.hiding;

    return hiding && hiding.sessionId === this.sceneService.scene.sessionId ? hiding.ids : [];
  }

  /**
   * Selects an object of the open scene, or clears the selection for null.
   */
  @BoundAction()
  public select(id: Nullable<SceneObjectId>): void {
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;

    this.selection = id && sessionId ? { id, sessionId } : null;
  }

  @BoundAction()
  public noteHovered(id: Nullable<SceneObjectId>): void {
    if (this.hovered === null || id === null || !isSameObject(this.hovered, id)) {
      this.hovered = id;
    }
  }

  public isHidden(id: SceneObjectId): boolean {
    return this.hidden.some((it: SceneObjectId) => isSameObject(it, id));
  }

  /**
   * Hides or shows an object of the open scene.
   */
  @BoundAction()
  public toggleHidden(id: SceneObjectId): void {
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;

    if (!sessionId) {
      return;
    }

    const hidden: ReadonlyArray<SceneObjectId> = this.hidden;

    this.hiding = {
      ids: this.isHidden(id) ? hidden.filter((it: SceneObjectId) => !isSameObject(it, id)) : [...hidden, id],
      sessionId,
    };
  }

  /**
   * Shows every hidden object again.
   */
  @BoundAction()
  public revealAll(): void {
    this.hiding = null;
  }

  /**
   * Object to describe, with its session, or null when the outline has no selected object.
   */
  @Computed()
  private get target(): Nullable<ILevelEditorSelection> {
    const id: Nullable<SceneObjectId> = this.selectedId;
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;

    return id && sessionId ? { id, sessionId } : null;
  }

  /**
   * Reads the description of `target` and follows its session's commits; null clears the description.
   */
  @BoundAction()
  private describe(target: Nullable<ILevelEditorSelection>): void {
    if (target) {
      void this.description.attach(target.sessionId, target.id);
    } else {
      this.description.detach();
    }
  }
}
