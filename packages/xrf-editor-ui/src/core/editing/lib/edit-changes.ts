import { Optional } from "@xrf/types";

/**
 * Keyed values that a step changes and restores.
 */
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
 * Values before and after one step, by key, across every part of the document.
 *
 * A key set to the value it already had is recorded but skipped by undo and redo, so a control that sends several keys
 * names the same ones each time.
 */
export class EditChanges {
  private readonly changes: Map<IEditedValues, Map<string, IValueChange>> = new Map();

  /**
   * Whether any value differs from the one before the step.
   */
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
   * Joins these changes with later ones.
   *
   * @param later - Changes made after these.
   * @returns Changes from the values before these to the values after the later ones.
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
   * Returns the values a step holds for one key.
   *
   * @param values - Part of the document.
   * @param key - Key of the part.
   * @returns The values before and after the step, or none when the step did not set the key.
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

  /**
   * Restores every changed value from one side of the step.
   */
  public put(side: keyof IValueChange): void {
    for (const [values, changes] of this.changes) {
      for (const key of this.getChangedKeys(values)) {
        values.put(key, changes.get(key)?.[side]);
      }
    }
  }

  /**
   * Notifies each part once of its changed keys.
   */
  public reveal(): void {
    for (const values of this.changes.keys()) {
      const keys: Array<string> = this.getChangedKeys(values);

      if (keys.length > 0) {
        values.reveal(keys);
      }
    }
  }
}
