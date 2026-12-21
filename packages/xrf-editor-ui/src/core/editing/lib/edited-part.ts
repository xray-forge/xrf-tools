import { comparer, Computed, makeObservable, ShallowObservable } from "@wirestate/mobx";
import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { IEditedValues } from "./edit-changes";
import { EditHistory } from "./edit-history";

/** The keys of a part; a record keyed by number names them as text. */
export type TEditKey<V extends object> = Extract<keyof V, string>;

/** What a part reads its values from and how it compares them. */
export interface IEditedPartOptions<S extends object, V extends object> {
  /** A key's value as the files say it. Pure: the answer depends on the source and the key alone. */
  read: <K extends TEditKey<V>>(source: S, key: K) => V[K];
  /** Whether two values write the same; compared by structure without it. */
  isSame?: <K extends TEditKey<V>>(left: V[K], right: V[K]) => boolean;
  /**
   * Whether an edited value is still made of what the files hold. One made of what they held before, such as pixels a
   * file was read with before it changed on disk, is let go when the files are read again rather than written over
   * them. Every value is without it.
   */
  isCurrent?: <K extends TEditKey<V>>(value: V[K], source: S) => boolean;
}

/** Told once which keys of a part an undo or a redo changed, with every value in place, to select and show them. */
export type TEditRevealListener<V extends object> = (keys: ReadonlyArray<TEditKey<V>>) => void;

/**
 * Values of one kind in a document, by key. A value says what the files would say, never what to do to them, so it can
 * be compared with them and put back.
 */
export interface IEditedPart<V extends object> {
  /** The edited values alone, which is what a save writes. */
  readonly changes: Readonly<Partial<V>>;
  get<K extends TEditKey<V>>(key: K): V[K];
  isEdited(key: TEditKey<V>): boolean;
  /**
   * @param key - A key of the part.
   * @returns Every value of it the document can still come to hold: edited, being saved, or put back by a step. What the
   * files say is not among them, and a value held elsewhere, such as pixels a backend keeps, can go once it is not.
   */
  getReached<K extends TEditKey<V>>(key: K): Array<V[K]>;
  /** Changes values, inside an edit or a gesture only. */
  change(values: Partial<V>): void;
  /**
   * Changes values back to what the files say, inside an edit or a gesture only.
   *
   * @param keys - Keys to change back; every edited one without them.
   */
  revert(keys?: ReadonlyArray<TEditKey<V>>): void;
  /**
   * Follows what undo and redo change, for a view to show it; the document knows no view.
   *
   * @param listener - Told the keys each undo or redo changed.
   * @returns Stops following.
   */
  onReveal(listener: TEditRevealListener<V>): () => void;
}

/**
 * The edits of one part over the document's source. The only place that says what a key's value is and whether it is
 * unsaved.
 */
export class EditedPart<S extends object, V extends object> implements IEditedPart<V>, IEditedValues {
  /** The values that differ from the source, and while a save writes also those it was given. */
  @ShallowObservable()
  private readonly edits: Map<TEditKey<V>, V[TEditKey<V>]> = new Map();

  /** The values given to the save writing now, which the files will say though the source does not yet. */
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
   * @param key - Key to compare.
   * @param previous - What the files said before.
   * @returns Whether they say something else for it now.
   */
  public isMoved(key: string, previous: S): boolean {
    return !this.isSame(this.options.read(previous, key as TEditKey<V>), this.read(key as TEditKey<V>));
  }

  /** Compares every edit with the source again, once that is another, and lets go of those no longer made of it. */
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

  /** Holds the values a save is about to write. */
  public beginSave(): void {
    this.sent = new Map(this.edits);
  }

  /**
   * Lets go of what a save was given. A value it wrote is saved however the files read back, unless edited since.
   *
   * @param isWritten - Whether the save wrote, so the source is what it left.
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

  /** Forgets every edit. */
  public clear(): void {
    this.edits.clear();
  }

  /** Changes a value as a part of the step being recorded. */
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
