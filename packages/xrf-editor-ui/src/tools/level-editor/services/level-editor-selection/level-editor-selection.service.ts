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

import { findSceneObject } from "@/tools/level-editor/lib/tools/scene-objects";
import { LevelEditorSceneService } from "@/tools/level-editor/services/level-editor-scene";

/** The selected object, with the session it was selected in. */
interface ILevelEditorSelection {
  sessionId: SessionId;
  id: SceneObjectId;
}

/** The hidden objects, with the session they were hidden in. */
interface ILevelEditorHidden {
  sessionId: SessionId;
  ids: ReadonlyArray<SceneObjectId>;
}

function isSameObject(first: SceneObjectId, second: SceneObjectId): boolean {
  return first.tool === second.tool && first.index === second.index;
}

/**
 * The open scene's selected, hovered and hidden objects, and the selected object described whole.
 *
 * Selection and hiding are tied to the session they were made in, so another open drops them; the selection also
 * drops once a re-read outline lacks the object. The outline lists objects only, so the selected object's description
 * is read on its own, and again once a commit names the scene's objects stale.
 */
@Injectable()
export class LevelEditorSelectionService {
  /** The object under the pointer while helpers are drawn, whose helper is lifted; null for none. */
  @RefObservable()
  public hovered: Nullable<SceneObjectId> = null;

  @Observable()
  private selection: Nullable<ILevelEditorSelection> = null;

  @RefObservable()
  private hiding: Nullable<ILevelEditorHidden> = null;

  /** The object the description is read of, which its query asks for. */
  private described: Nullable<SceneObjectId> = null;

  /** The selected object described whole, for the Inspector; read when it is selected. */
  public readonly description: SessionPartResource<Nullable<SceneObjectDescription>>;

  private stopFollowing: Nullable<() => void> = null;

  public constructor(
    private readonly sceneService: LevelEditorSceneService = inject(LevelEditorSceneService),
    eventBus: EventBus = inject(EventBus)
  ) {
    this.description = new SessionPartResource(eventBus, [SCENE_OBJECTS_PART], (sessionId: SessionId) =>
      // Read only while an object is described: following none detaches the resource.
      levelsCommands.describeSceneObject(sessionId, this.described as SceneObjectId)
    );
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

  /** The selected object as the open scene's outline lists it. */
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
   * The selected object described whole, once read; none while another object's description is still held, or for an
   * object the scene no longer holds.
   */
  @Computed()
  public get selectedDescription(): Nullable<SceneObjectDescription> {
    const id: Nullable<SceneObjectId> = this.selectedId;
    const description: Nullable<SceneObjectDescription> = this.description.value;

    return id && description && isSameObject(description.id, id) ? description : null;
  }

  /** The open scene's hidden objects, in the order they were hidden. */
  @Computed()
  public get hidden(): ReadonlyArray<SceneObjectId> {
    const hiding: Nullable<ILevelEditorHidden> = this.hiding;

    return hiding && hiding.sessionId === this.sceneService.scene.sessionId ? hiding.ids : [];
  }

  /**
   * Selects one object of the open scene; null selects nothing.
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
   * Hides or shows one object of the open scene, as an Outliner row's eye does.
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

  /** Shows every hidden object again. */
  @BoundAction()
  public revealAll(): void {
    this.hiding = null;
  }

  /** The object to describe, with its session: the selected one while the open scene's outline lists it. */
  @Computed()
  private get target(): Nullable<ILevelEditorSelection> {
    const id: Nullable<SceneObjectId> = this.selectedId;
    const sessionId: Nullable<SessionId> = this.sceneService.scene.sessionId;

    return id && sessionId ? { id, sessionId } : null;
  }

  /** Reads `target`'s description, following its session's commits; none lets the description go. */
  @BoundAction()
  private describe(target: Nullable<ILevelEditorSelection>): void {
    this.described = target?.id ?? null;

    if (target) {
      void this.description.attach(target.sessionId);
    } else {
      this.description.detach();
    }
  }
}
