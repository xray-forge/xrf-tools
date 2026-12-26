/**
 * Path used in a field, with the time of use.
 */
export interface IPathRecord {
  path: string;
  /** Time of use in milliseconds since the epoch, shown as an age; it does not define the order. */
  at: number;
}

/**
 * History of a path field, with the actions on it.
 */
export interface IPathFieldRecents {
  /** Remembered paths, newest first. */
  records: ReadonlyArray<IPathRecord>;
  /** Fills the field with a remembered path. */
  pick: (path: string) => void;
  /** Removes a path from the history. */
  forget: (path: string) => void;
}
