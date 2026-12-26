import { BoundAction, Computed, makeObservable, RefObservable } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { EditChanges, IEditedValues } from "./edit-changes";
import { IEditHistory } from "./tool-document";

/**
 * Most steps kept; the oldest is dropped first.
 */
export const STEP_LIMIT: number = 100;

/**
 * Step made over time, such as a drag.
 *
 * Any other edit, an undo, a redo or a save commits it first. Its methods do nothing once it has ended.
 */
export interface IEditGesture {
  /** Changes values as `EditedDocument.edit` does, as part of the gesture's step. */
  change(change: () => void): void;
  commit(): void;
  /**
   * Restores the values without adding a step, and keeps the redo steps.
   */
  cancel(): void;
}

interface IEditStep {
  readonly label: string;
  readonly changes: EditChanges;
}

interface IOpenGesture extends IEditStep {
  readonly handle: IEditGesture;
}

/**
 * Undo and redo steps of a document, and the only place that opens, joins, seals and closes them.
 */
export class EditHistory implements IEditHistory {
  @RefObservable()
  private done: ReadonlyArray<IEditStep> = [];

  @RefObservable()
  private undone: ReadonlyArray<IEditStep> = [];

  @RefObservable()
  private gesture: Nullable<IOpenGesture> = null;

  /** Changes recorded by the running callback. */
  private recording: Nullable<EditChanges> = null;

  /** Whether the next edit starts a new step, regardless of its keys. */
  private isSealed: boolean = true;

  public constructor() {
    makeObservable(this);
  }

  @Computed()
  public get undoLabel(): Nullable<string> {
    return (this.isGestureChanged ? this.gesture : this.done.at(-1))?.label ?? null;
  }

  @Computed()
  public get redoLabel(): Nullable<string> {
    return this.isGestureChanged ? null : (this.undone.at(-1)?.label ?? null);
  }

  /**
   * Every step kept, done or undone, and the open gesture.
   */
  private get steps(): Array<IEditStep> {
    return [...this.done, ...this.undone, ...(this.gesture ? [this.gesture] : [])];
  }

  /**
   * Whether the open gesture has changed anything, so undo takes it back and redo is unavailable.
   */
  @Computed()
  private get isGestureChanged(): boolean {
    return this.gesture !== null && this.gesture.changes.hasEffect;
  }

  @BoundAction()
  public undo(): void {
    this.settle();

    const step: Nullable<IEditStep> = this.done.at(-1) ?? null;

    if (step) {
      this.done = this.done.slice(0, -1);
      this.undone = [...this.undone, step];
      step.changes.put("before");
      step.changes.reveal();
    }
  }

  @BoundAction()
  public redo(): void {
    this.settle();

    const step: Nullable<IEditStep> = this.undone.at(-1) ?? null;

    if (step) {
      this.undone = this.undone.slice(0, -1);
      this.done = [...this.done, step];
      step.changes.put("after");
      step.changes.reveal();
    }
  }

  @BoundAction()
  public seal(): void {
    this.isSealed = true;
  }

  /**
   * Commits the open gesture and seals the last step.
   */
  @BoundAction()
  public settle(): void {
    this.commitGesture();
    this.seal();
  }

  /**
   * Forgets every step and the open gesture, leaving the values unchanged.
   */
  @BoundAction()
  public clear(): void {
    this.ensureNotRecording();

    this.done = [];
    this.undone = [];
    this.gesture = null;
    this.seal();
  }

  /** Records a step; see `EditedDocument.edit`. */
  @BoundAction()
  public edit(label: string, change: () => void): void {
    this.commitGesture();
    this.append(label, this.collect(change));
  }

  /**
   * Opens a gesture; see `EditedDocument.begin`.
   */
  @BoundAction()
  public begin(label: string): IEditGesture {
    this.settle();

    const handle: IEditGesture = {
      change: (change: () => void) => this.changeGesture(handle, change),
      commit: () => this.endGesture(handle, true),
      cancel: () => this.endGesture(handle, false),
    };

    this.gesture = { handle, label, changes: new EditChanges() };

    return handle;
  }

  /**
   * Records a value that the running edit is about to change.
   *
   * @throws {XrfApplicationError} When no edit is running.
   */
  public record(values: IEditedValues, key: string, before: unknown, after: unknown): void {
    if (!this.recording) {
      throw new XrfApplicationError(`'${key}' was changed outside an edit.`);
    }

    this.recording.add(values, key, before, after);
  }

  /**
   * Returns the keys of a part changed by any step, done or undone, or by the open gesture.
   *
   * @param values - Part of the document.
   * @returns The keys, repeated when several steps changed one.
   */
  public getChangedKeys(values: IEditedValues): Array<string> {
    return this.steps.flatMap((step: IEditStep) => step.changes.getChangedKeys(values));
  }

  /**
   * Returns every value that undo, redo or cancelling the gesture can restore for a key.
   *
   * @param values - Part of the document.
   * @param key - Key of the part.
   */
  public getValues(values: IEditedValues, key: string): Array<unknown> {
    return this.steps.flatMap((step: IEditStep) => step.changes.getValues(values, key));
  }

  /**
   * Runs an edit's callback and returns its changes, or restores every value when it fails.
   */
  private collect(change: () => void): EditChanges {
    this.ensureNotRecording();

    const changes: EditChanges = new EditChanges();

    this.recording = changes;

    try {
      const answer: unknown = change();

      if (answer instanceof Promise) {
        throw new XrfApplicationError("An edit cannot wait: wait first, then edit.");
      }
    } catch (error: unknown) {
      changes.put("before");

      throw error;
    } finally {
      this.recording = null;
    }

    return changes;
  }

  /**
   * Adds a step, or joins it to the last one when that is not sealed and has the same keys.
   *
   * A joined step that ends where it started is removed.
   */
  private append(label: string, changes: EditChanges): void {
    if (!changes.hasEffect) {
      return;
    }

    const last: Nullable<IEditStep> = this.isSealed ? null : (this.done.at(-1) ?? null);
    const isJoined: boolean = last !== null && last.changes.hasSameKeys(changes);
    const step: IEditStep = { label, changes: last && isJoined ? last.changes.join(changes) : changes };
    const earlier: ReadonlyArray<IEditStep> = isJoined ? this.done.slice(0, -1) : this.done;
    const isKept: boolean = step.changes.hasEffect;

    this.done = isKept ? [...earlier, step].slice(-STEP_LIMIT) : earlier;
    this.undone = [];
    this.isSealed = !isKept;
  }

  @BoundAction()
  private changeGesture(handle: IEditGesture, change: () => void): void {
    if (this.gesture?.handle === handle) {
      const changes: EditChanges = this.collect(change);

      this.gesture = { ...this.gesture, changes: this.gesture.changes.join(changes) };
    }
  }

  @BoundAction()
  private endGesture(handle: IEditGesture, isCommitted: boolean): void {
    if (this.gesture?.handle !== handle) {
      return;
    }

    if (isCommitted) {
      this.settle();
    } else {
      this.ensureNotRecording();
      this.gesture.changes.put("before");
      this.gesture = null;
    }
  }

  private commitGesture(): void {
    this.ensureNotRecording();

    const gesture: Nullable<IOpenGesture> = this.gesture;

    if (gesture) {
      this.gesture = null;
      this.append(gesture.label, gesture.changes);
      this.seal();
    }
  }

  private ensureNotRecording(): void {
    if (this.recording) {
      throw new XrfApplicationError("An edit was still being made: one cannot hold another, an undo or a save.");
    }
  }
}
