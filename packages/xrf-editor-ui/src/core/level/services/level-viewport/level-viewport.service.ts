import { Injectable, OnDeactivation } from "@wirestate/core";
import { BoundAction, Computed, RefObservable } from "@wirestate/mobx";
import { LevelObject } from "@xrf/ipc/types/xrf-level-presentation";
import { Nullable } from "@xrf/types";

import { toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";
import { ELevelPick, TLevelPick } from "@/core/level/lib/pick/level-pick";

/**
 * Effect of a pick on the selection.
 */
export enum ELevelSelectionMode {
  /** Selects the picked object alone, or nothing for a surface or an empty pick. */
  REPLACE = "replace",
  /** Adds the picked object to the selection or removes it; any other pick replaces the selection. */
  TOGGLE = "toggle",
}

/**
 * Service for the selection, hovered and hidden objects of the level viewport, and its coordinate field.
 *
 * It binds no keys; each tool binds its own.
 */
@Injectable()
export class LevelViewportService {
  /**
   * Last pick and active element of the selection, shown by the readout and the Inspector, or null for none.
   */
  @RefObservable()
  public picked: Nullable<TLevelPick> = null;

  /** Selected objects, in the order they were chosen. */
  @RefObservable()
  public selected: ReadonlyArray<LevelObject> = [];

  /** Objects hidden until revealed or until another level opens. */
  @RefObservable()
  public hidden: ReadonlyArray<LevelObject> = [];

  /** Object under the pointer while helpers are shown, which highlights its helper. */
  @RefObservable()
  public hovered: Nullable<LevelObject> = null;

  /**
   * Whether the current pick was found again in new level parts, or dropped with them, rather than picked by the user.
   *
   * Views then update it in place instead of bringing it into view.
   */
  @RefObservable()
  public isPickRelocated: boolean = false;

  /** Whether the next click focuses the lens instead of selecting. */
  @RefObservable()
  public isFocusPicking: boolean = false;

  /** Whether the coordinate field replaces the camera readout. */
  @RefObservable()
  public isGoingTo: boolean = false;

  /**
   * Keys of the selected objects.
   */
  @Computed()
  public get selectedKeys(): ReadonlySet<string> {
    return new Set(this.selected.map((object: LevelObject) => toLevelObjectKey(object.id)));
  }

  /**
   * Keys of the hidden objects.
   */
  @Computed()
  public get hiddenKeys(): ReadonlySet<string> {
    return new Set(this.hidden.map((object: LevelObject) => toLevelObjectKey(object.id)));
  }

  /**
   * Sets the object under the pointer, or null for none.
   */
  @BoundAction()
  public noteHovered(object: Nullable<LevelObject>): void {
    if (this.hovered === null || object === null || toLevelObjectKey(this.hovered.id) !== toLevelObjectKey(object.id)) {
      this.hovered = object;
    }
  }

  /**
   * Applies a pick to the selection.
   *
   * @param pick - Picked surface or object, or null for nothing.
   * @param mode - Whether the pick replaces the selection or toggles its object.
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
   * Selects several objects at once, as a range in the Outliner does.
   *
   * @param objects - Objects to select.
   * @param active - Pick shown by the readout and the Inspector.
   */
  @BoundAction()
  public noteSelected(objects: ReadonlyArray<LevelObject>, active: TLevelPick): void {
    this.picked = active;
    this.selected = objects;
    this.isPickRelocated = false;
  }

  /**
   * Updates the pick after the level's parts were read anew.
   *
   * @param pick - Pick in the new parts, or null when it is gone.
   * @param selected - Selected objects in the new parts.
   * @param hidden - Hidden objects in the new parts.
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
   * Sets whether the next click focuses the lens instead of selecting.
   */
  @BoundAction()
  public setFocusPicking(isPicking: boolean): void {
    this.isFocusPicking = isPicking;
  }

  /**
   * Clears the selection.
   */
  @BoundAction()
  public clearPicked(): void {
    this.notePicked(null);
  }

  /**
   * Hides the selected objects, which stay selected.
   */
  @BoundAction()
  public hideSelected(): void {
    const hidden: ReadonlySet<string> = this.hiddenKeys;

    this.hidden = [
      ...this.hidden,
      ...this.selected.filter((object: LevelObject) => !hidden.has(toLevelObjectKey(object.id))),
    ];
  }

  /**
   * Hides an object, or shows it when it is hidden.
   */
  @BoundAction()
  public toggleHidden(object: LevelObject): void {
    const key: string = toLevelObjectKey(object.id);

    this.hidden = this.hiddenKeys.has(key)
      ? this.hidden.filter((it: LevelObject) => toLevelObjectKey(it.id) !== key)
      : [...this.hidden, object];
  }

  /**
   * Hides every object except the selected ones, which are shown.
   *
   * @param objects - Every object of the open level.
   */
  @BoundAction()
  public isolateSelected(objects: ReadonlyArray<LevelObject>): void {
    const selected: ReadonlySet<string> = this.selectedKeys;

    this.hidden = objects.filter((object: LevelObject) => !selected.has(toLevelObjectKey(object.id)));
  }

  /**
   * Shows every hidden object.
   */
  @BoundAction()
  public revealAll(): void {
    this.hidden = [];
  }

  /**
   * Opens the coordinate field.
   */
  @BoundAction()
  public openGoTo(): void {
    this.isGoingTo = true;
  }

  /**
   * Closes the coordinate field.
   */
  @BoundAction()
  public closeGoTo(): void {
    this.isGoingTo = false;
  }

  /**
   * Clears the selection, the hidden and hovered objects, focus picking and the coordinate field.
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
