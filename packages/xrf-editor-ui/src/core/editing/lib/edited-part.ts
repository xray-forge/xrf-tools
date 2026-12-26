import { comparer, Computed, makeObservable, ShallowObservable } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { IEditedValues } from "./edit-changes";
import { EditHistory } from "./edit-history";

/**
 * Keys of a part; a record keyed by number has them as text.
 */
export type TEditKey<V extends object> = Extract<keyof V, string>;

/**
 * Functions that read and compare a part's values.
 */
export interface IEditedPartOptions<S extends object, V extends object> {
  /** Reads a key's value from the files' content. Must be pure. */
  read: <K extends TEditKey<V>>(source: S, key: K) => V[K];
  /** Returns whether two values write the same content; by default they are compared by structure. */
  isSame?: <K extends TEditKey<V>>(left: V[K], right: V[K]) => boolean;
  /**
   * Returns whether an edited value is still based on the files' current content; every value is when omitted.
   *
   * An outdated value, such as pixels read before the file changed on disk, is dropped when the files are read again.
   */
  isCurrent?: <K extends TEditKey<V>>(value: V[K], source: S) => boolean;
}

/**
 * Listener called once per undo or redo with the changed keys, after every value is in place.
 */
export type TEditRevealListener<V extends object> = (keys: ReadonlyArray<TEditKey<V>>) => void;

/**
 * Values of one type in a document, by key.
 *
 * A value is the content the files would have, never an operation on it, so it can be compared and restored.
 */
export interface IEditedPart<V extends object> {
  /** Edited values only, which a save writes. */
  readonly changes: Readonly<Partial<V>>;
  get<K extends TEditKey<V>>(key: K): V[K];
  isEdited(key: TEditKey<V>): boolean;
  /**
   * Returns every value the document can still hold for a key: edited, being saved, or restorable by a step.
   *
   * The files' value is not included. A resource behind a value, such as pixels a backend keeps, can be released once
   * the value is not returned.
   *
   * @param key - Key of the part.
   */
  getReached<K extends TEditKey<V>>(key: K): Array<V[K]>;
  /**
   * Changes values; call it only inside an edit or a gesture.
   */
  change(values: Partial<V>): void;
  /**
   * Reverts values to the files' content; call it only inside an edit or a gesture.
   *
   * @param keys - Keys to revert; every edited one by default.
   */
  revert(keys?: ReadonlyArray<TEditKey<V>>): void;
  /**
   * Subscribes to the keys that undo and redo change, so a view can show them.
   *
   * @param listener - Called with the keys each undo or redo changed.
   * @returns Unsubscribes.
   */
  onReveal(listener: TEditRevealListener<V>): () => void;
}

/**
 * Edits of one part over the document's source, and the only place that decides a key's value and whether it is
 * unsaved.
 */
export class EditedPart<S extends object, V extends object> implements IEditedPart<V>, IEditedValues {
  /** Values that differ from the source and, during a save, also those being written. */
  @ShallowObservable()
  private readonly edits: Map<TEditKey<V>, V[TEditKey<V>]> = new Map();

  /** Values the running save writes, which the source does not have yet. */
  private sent: Nullable<ReadonlyMap<TEditKey<V>, V[TEditKey<V>]>> = null;

  private readonly revealed: Set<TEditRevealListener<V>> = new Set();

  public constructor(
    private readonly document: { readonly source: Nullable<S> },
    private readonly history: EditHistory,
    private readonly options: IEditedPartOptions<S, V>
  ) {
    makeObservable(this);
  }

  public get editedCount(): number {
    return this.edits.size;
  }

  @Computed()
  public get changes(): Readonly<Partial<V>> {
    const changes: Partial<V> = {};

    for (const [key, value] of this.edits) {
      changes[key] = value;
    }

    return changes;
  }

  public get<K extends TEditKey<V>>(key: K): V[K] {
    return this.edits.has(key) ? (this.edits.get(key) as V[K]) : this.read(key);
  }

  public isEdited(key: TEditKey<V>): boolean {
    return this.edits.has(key);
  }

  public getReached<K extends TEditKey<V>>(key: K): Array<V[K]> {
    const values: Array<unknown> = [...this.history.getValues(this, key)];

    if (this.edits.has(key)) {
      values.push(this.edits.get(key));
    }

    if (this.sent?.has(key)) {
      values.push(this.sent.get(key));
    }

    return values as Array<V[K]>;
  }

  public change(values: Partial<V>): void {
    for (const key of Object.keys(values) as Array<TEditKey<V>>) {
      this.set(key, values[key] as V[TEditKey<V>]);
    }
  }

  public revert(keys: ReadonlyArray<TEditKey<V>> = [...this.edits.keys()]): void {
    keys.forEach((key: TEditKey<V>) => this.set(key, this.read(key)));
  }

  public isSame(left: V[TEditKey<V>], right: V[TEditKey<V>]): boolean {
    return (this.options.isSame ?? comparer.structural)(left, right);
  }

  public put(key: TEditKey<V>, value: V[TEditKey<V>]): void {
    if (!this.sent?.has(key) && this.isSame(value, this.read(key))) {
      this.edits.delete(key);
    } else {
      this.edits.set(key, value);
    }
  }

  public onReveal(listener: TEditRevealListener<V>): () => void {
    this.revealed.add(listener);

    return () => this.revealed.delete(listener);
  }

  public reveal(keys: ReadonlyArray<TEditKey<V>>): void {
    this.revealed.forEach((listener: TEditRevealListener<V>) => listener(keys));
  }

  /**
   * Returns whether the files' value of a key differs from an earlier one.
   *
   * @param key - Key to compare.
   * @param previous - Earlier content of the files.
   */
  public isMoved(key: string, previous: S): boolean {
    return !this.isSame(this.options.read(previous, key as TEditKey<V>), this.read(key as TEditKey<V>));
  }

  /**
   * Compares every edit with a new source, dropping those equal to it or no longer based on it.
   */
  public refresh(): void {
    const source: Nullable<S> = this.document.source;

    for (const [key, value] of [...this.edits]) {
      if (source && !this.sent?.has(key) && this.options.isCurrent?.(value, source) === false) {
        this.edits.delete(key);
      } else {
        this.put(key, value);
      }
    }
  }

  /**
   * Remembers the values a save is about to write.
   */
  public beginSave(): void {
    this.sent = new Map(this.edits);
  }

  /**
   * Forgets the values being saved.
   *
   * A written value counts as saved even when the files read back differently, unless it was edited since.
   *
   * @param isWritten - Whether the save wrote, so the source is its result.
   */
  public endSave(isWritten: boolean): void {
    const sent: ReadonlyMap<TEditKey<V>, V[TEditKey<V>]> = this.sent ?? new Map();

    this.sent = null;

    for (const [key, value] of sent) {
      if (isWritten && this.isSame(this.get(key), value)) {
        this.edits.delete(key);
      }
    }

    this.refresh();
  }

  /**
   * Forgets every edit.
   */
  public clear(): void {
    this.edits.clear();
  }

  /**
   * Changes a value as part of the step being recorded.
   */
  private set<K extends TEditKey<V>>(key: K, value: V[K]): void {
    this.history.record(this, key, this.get(key), value);
    this.put(key, value);
  }

  private read<K extends TEditKey<V>>(key: K): V[K] {
    if (!this.document.source) {
      throw new XrfApplicationError(`'${key}' was read from a closed document.`);
    }

    return this.options.read(this.document.source, key);
  }
}
