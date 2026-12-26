/**
 * Position of a value inside a logged line.
 */
export interface ILogValuePlace {
  /** Number of containers around it. */
  depth: number;
  /** Containers around it, outermost first; a reference back to one is circular. */
  ancestors: ReadonlyArray<object>;
}
