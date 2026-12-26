/**
 * Labelled figure in the hover of a status segment.
 */
export interface IShellStatusDetail {
  label: string;
  value: string;
  /** Whether the row is indented as a part of the row above it. */
  isNested?: boolean;
}
