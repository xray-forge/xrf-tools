/**
 * Option of a choice shown by a form row, the settings or a toolbar popover.
 */
export interface IChoiceFormRowOption<T extends string> {
  value: T;
  label: string;
  /** Accessible name, when the visible label needs more context. */
  "aria-label"?: string;
  /** Whether the option is shown greyed out and cannot be chosen. */
  isDisabled?: boolean;
}
