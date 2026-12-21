import { BoundAction, Computed, makeObservable, RefObservable } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { EditChanges, IEditedValues } from "./edit-changes";
import { IEditHistory } from "./tool-document";

/** Steps kept; the oldest goes first. */
export const STEP_LIMIT: number = 100;

/**
 * One step made over time, such as a drag. Any other edit, an undo, a redo or a save commits it first; once it has
 * ended, its methods do nothing.
 */
export interface IEditGesture {
  /** Changes values as `EditedDocument.edit` does, into the gesture's step. */
  change(change: () => void): void;
  commit(): void;
  /** Puts the values back and leaves no step, with what can be redone as it was. */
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
 * Records a document's steps and moves through them. The only place a step is opened, joined, sealed and closed.
 */
export class EditHistory implements IEditHistory {
  @RefObservable()
  private done: ReadonlyArray<IEditStep> = [];

  @RefObservable()
  private undone: ReadonlyArray<IEditStep> = [];

  @RefObservable()
  private gesture: Nullable<IOpenGesture> = null;

  /** What the callback running now has changed. */
  private recording: Nullable<EditChanges> = null;

  /** Whether the next edit starts a step, whatever it changes. */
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

  /** Every step kept, done or undone, and the open gesture. */
  private get steps(): Array<IEditStep> {
    return [...this.done, ...this.undone, ...(this.gesture ? [this.gesture] : [])];
  }

  /** Whether the open gesture is a step already, which undo takes back and redo cannot go past. */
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

  /** Commits the open gesture and seals, before anything that is no edit to the same keys. */
  @BoundAction()
  public settle(): void {
    this.commitGesture();
    this.seal();
  }

  /** Forgets every step and the open gesture, leaving the values as they are. */
  @BoundAction()
  public clear(): void {
    this.ensureNotRecording();

    this.done = [];
    this.undone = [];
    this.gesture = null;
    this.seal();
  }

  /** See `EditedDocument.edit`. */
  @BoundAction()
  public edit(label: string, change: () => void): void {
    this.commitGesture();
    this.append(label, this.collect(change));
  }

  /** See `EditedDocument.begin`. */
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
   * Takes a value an edit is about to change into the step being recorded.
   */
  public record(values: IEditedValues, key: string, before: unknown, after: unknown): void {
    if (!this.recording) {
      throw new XrfApplicationError(`'${key}' was changed outside an edit.`);
    }

    this.recording.add(values, key, before, after);
  }

  /**
   * @param values - A part of the document.
   * @returns Its keys changed by a step, done or undone, or by the open gesture.
   */
  public getChangedKeys(values: IEditedValues): Array<string> {
    return this.steps.flatMap((step: IEditStep) => step.changes.getChangedKeys(values));
  }

  /**
   * @param values - A part of the document.
   * @param key - One of its keys.
   * @returns Every value a step, done or undone, or the open gesture can put back for that key.
   */
  public getValues(values: IEditedValues, key: string): Array<unknown> {
    return this.steps.flatMap((step: IEditStep) => step.changes.getValues(values, key));
  }

  /**
   * Runs an edit's callback and takes what it changed, or puts everything back where it fails.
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
   * Adds a step, or joins it to the last one where nothing sealed that and both were given the same keys. A joined step
   * back where it started is gone.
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
