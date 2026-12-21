import { Optional } from "@xrf/types";

/** The keyed values a step changes, as it needs them to go back and forth. */
export interface IEditedValues {
  isSame(left: unknown, right: unknown): boolean;
  put(key: string, value: unknown): void;
  reveal(keys: ReadonlyArray<string>): void;
}

interface IValueChange {
  readonly before: unknown;
  readonly after: unknown;
}

/**
 * The values before and after of every key one step was given, whichever parts of the document they belong to. A key
 * given the value it had is kept, so a control that sends several keys names the same ones each time, and is passed
 * over by everything that goes back and forth.
 */
export class EditChanges {
  private readonly changes: Map<IEditedValues, Map<string, IValueChange>> = new Map();

  /** Whether any value differs from what it was. */
  public get hasEffect(): boolean {
    return [...this.changes.keys()].some((values: IEditedValues) => this.getChangedKeys(values).length > 0);
  }

  public add(values: IEditedValues, key: string, before: unknown, after: unknown): void {
    const changes: Map<string, IValueChange> = this.changes.get(values) ?? new Map();
    const earlier: Optional<IValueChange> = changes.get(key);

    changes.set(key, { before: earlier ? earlier.before : before, after });
    this.changes.set(values, changes);
  }

  /**
   * @param later - What was changed after these.
   * @returns Both as one: from the values before these to the values after the later ones.
   */
  public join(later: EditChanges): EditChanges {
    const joined: EditChanges = new EditChanges();

    for (const source of [this, later]) {
      for (const [values, changes] of source.changes) {
        for (const [key, { before, after }] of changes) {
          joined.add(values, key, before, after);
        }
      }
    }

    return joined;
  }

  public hasSameKeys(other: EditChanges): boolean {
    return (
      this.changes.size === other.changes.size &&
      [...this.changes].every(([values, changes]: [IEditedValues, Map<string, IValueChange>]) => {
        const others: Optional<Map<string, IValueChange>> = other.changes.get(values);

        return others?.size === changes.size && [...changes.keys()].every((key: string) => others.has(key));
      })
    );
  }

  /**
   * @param values - A part of the document.
   * @param key - One of its keys.
   * @returns The values on both sides of the step for that key, where it was given one.
   */
  public getValues(values: IEditedValues, key: string): Array<unknown> {
    const change: Optional<IValueChange> = this.changes.get(values)?.get(key);

    return change ? [change.before, change.after] : [];
  }

  public getChangedKeys(values: IEditedValues): Array<string> {
    return [...(this.changes.get(values) ?? [])]
      .filter(([, { before, after }]: [string, IValueChange]) => !values.isSame(before, after))
      .map(([key]: [string, IValueChange]) => key);
  }

  /** Puts every changed value on one side of the step in place. */
  public put(side: keyof IValueChange): void {
    for (const [values, changes] of this.changes) {
      for (const key of this.getChangedKeys(values)) {
        values.put(key, changes.get(key)?.[side]);
      }
    }
  }

  /** Tells each part once which of its keys changed. */
  public reveal(): void {
    for (const values of this.changes.keys()) {
      const keys: Array<string> = this.getChangedKeys(values);

      if (keys.length > 0) {
        values.reveal(keys);
      }
    }
  }
}
