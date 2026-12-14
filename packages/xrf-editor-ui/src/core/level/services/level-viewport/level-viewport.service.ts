import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { LevelObject } from "@xrf/ipc/types/xrf-level-presentation";
import { Nullable } from "@xrf/types";

import { toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";
import { ELevelPick, TLevelPick } from "@/core/level/lib/pick/level-pick";

/** How a pick changes what is selected. */
export enum ELevelSelectionMode {
  /** It is the selection: its object alone, or nothing for anything else. */
  REPLACE = "replace",
  /** Its object joins the selection, or leaves it where it was in it. */
  TOGGLE = "toggle",
}

/**
 * What is selected in the level's viewport, what is hovered and hidden of it, and the readout's go-to field. It answers
 * no key: a tool binds the keys over it in its own services, as the level viewer's objects service does.
 */
@Injectable()
export class LevelViewportService {
  /**
   * What was picked last, the selection's active element: what the readout and the Inspector show. Null where nothing
   * of the level is picked.
   */
  @RefObservable()
  public picked: Nullable<TLevelPick> = null;

  /** The level objects selected, in the order they were chosen; the active one is `picked`'s. */
  @RefObservable()
  public selected: ReadonlyArray<LevelObject> = [];

  /** The level objects hidden until revealed or another level opens. */
  @RefObservable()
  public hidden: ReadonlyArray<LevelObject> = [];

  /** The level object under the pointer while helpers are drawn, whose helper is lifted and its model boxed. */
  @RefObservable()
  public hovered: Nullable<LevelObject> = null;

  /**
   * Whether what is picked was found again in the open level's parts read anew, or let go with what it named, rather
   * than picked: what shows it follows it without showing it afresh.
   */
  @RefObservable()
  public isPickRelocated: boolean = false;

  /** Whether the next click in the viewport focuses the lens where it lands, rather than selecting what it meets. */
  @RefObservable()
  public isFocusPicking: boolean = false;

  /** Whether the camera readout stands open as the field coordinates are typed or pasted into, to go to them. */
  @RefObservable()
  public isGoingTo: boolean = false;

  /** The selected objects' keys. */
  @Computed()
  public get selectedKeys(): ReadonlySet<string> {
    return new Set(this.selected.map((object: LevelObject) => toLevelObjectKey(object.id)));
  }

  /** The hidden objects' keys. */
  @Computed()
  public get hiddenKeys(): ReadonlySet<string> {
    return new Set(this.hidden.map((object: LevelObject) => toLevelObjectKey(object.id)));
  }

  /**
   * @param object - The level object under the pointer, or null for none.
   */
  @BoundAction()
  public noteHovered(object: Nullable<LevelObject>): void {
    if (this.hovered === null || object === null || toLevelObjectKey(this.hovered.id) !== toLevelObjectKey(object.id)) {
      this.hovered = object;
    }
  }

  /**
   * @param pick - What a click or a row picked, or null for nothing of the level.
   * @param mode - How it changes the selection: an object toggled in or out of it, or the selection replaced.
   */
  @BoundAction()
  public notePicked(pick: Nullable<TLevelPick>, mode: ELevelSelectionMode = ELevelSelectionMode.REPLACE): void {
    this.isPickRelocated = false;

    if (mode === ELevelSelectionMode.TOGGLE && pick?.kind === ELevelPick.OBJECT) {
      const key: string = toLevelObjectKey(pick.object.id);

      if (this.selectedKeys.has(key)) {
        const isActive: boolean =
          this.picked?.kind === ELevelPick.OBJECT && toLevelObjectKey(this.picked.object.id) === key;

        this.selected = this.selected.filter((object: LevelObject) => toLevelObjectKey(object.id) !== key);
        this.picked = isActive ? null : this.picked;
      } else {
        this.selected = [...this.selected, pick.object];
        this.picked = pick;
      }

      return;
    }

    this.picked = pick;
    this.selected = pick?.kind === ELevelPick.OBJECT ? [pick.object] : [];
  }

  /**
   * Selects a run of objects at once, as a range chosen in the Outliner does.
   *
   * @param objects - The objects selected.
   * @param active - The one picked last, which the readout and the Inspector show.
   */
  @BoundAction()
  public noteSelected(objects: ReadonlyArray<LevelObject>, active: TLevelPick): void {
    this.picked = active;
    this.selected = objects;
    this.isPickRelocated = false;
  }

  /**
   * @param pick - What was picked, as the open level's parts read anew name it, or null where they name it no longer.
   * @param selected - The objects selected, as they name them, those gone left out.
   * @param hidden - The objects hidden, as they name them, those gone left out.
   */
  @BoundAction()
  public notePickRelocated(
    pick: Nullable<TLevelPick>,
    selected: ReadonlyArray<LevelObject> = this.selected,
    hidden: ReadonlyArray<LevelObject> = this.hidden
  ): void {
    this.picked = pick;
    this.selected = selected;
    this.hidden = hidden;
    this.isPickRelocated = true;
  }

  /**
   * @param isPicking - Whether the next click focuses the lens rather than selecting.
   */
  @BoundAction()
  public setFocusPicking(isPicking: boolean): void {
    this.isFocusPicking = isPicking;
  }

  /** Drops what is selected, as `Escape` over the scene does. */
  @BoundAction()
  public clearPicked(): void {
    this.notePicked(null);
  }

  /** Hides the selected objects, which stay selected. */
  @BoundAction()
  public hideSelected(): void {
    const hidden: ReadonlySet<string> = this.hiddenKeys;

    this.hidden = [
      ...this.hidden,
      ...this.selected.filter((object: LevelObject) => !hidden.has(toLevelObjectKey(object.id))),
    ];
  }

  /**
   * Hides one object, or shows it again where it is hidden, as an Outliner row's eye does.
   *
   * @param object - The object.
   */
  @BoundAction()
  public toggleHidden(object: LevelObject): void {
    const key: string = toLevelObjectKey(object.id);

    this.hidden = this.hiddenKeys.has(key)
      ? this.hidden.filter((it: LevelObject) => toLevelObjectKey(it.id) !== key)
      : [...this.hidden, object];
  }

  /**
   * Hides every object but the selected, and shows the selected where they were hidden.
   *
   * @param objects - Every object of the open level.
   */
  @BoundAction()
  public isolateSelected(objects: ReadonlyArray<LevelObject>): void {
    const selected: ReadonlySet<string> = this.selectedKeys;

    this.hidden = objects.filter((object: LevelObject) => !selected.has(toLevelObjectKey(object.id)));
  }

  /** Shows every hidden object again. */
  @BoundAction()
  public revealAll(): void {
    this.hidden = [];
  }

  /** Opens the field to go to coordinates in. */
  @BoundAction()
  public openGoTo(): void {
    this.isGoingTo = true;
  }

  /** Closes the field to go to coordinates in, gone there or not. */
  @BoundAction()
  public closeGoTo(): void {
    this.isGoingTo = false;
  }

  /**
   * Forgets the open level's selection, hidden and hovered objects and an open go-to field, so a closed viewer shows
   * none.
   */
  @BoundAction()
  public clear(): void {
    this.notePicked(null);
    this.hidden = [];
    this.hovered = null;
    this.isFocusPicking = false;
    this.isGoingTo = false;
  }

  @OnDeactivation()
  public onDeactivation(): void {
    this.clear();
  }
}
