import { IChoiceFormRowOption } from "#/form/choice-row";

/**
 * Option of a choice list, with an optional section and description.
 */
export interface IChoiceListFormRowOption<T extends string> extends IChoiceFormRowOption<T> {
  /** Section heading, drawn once over neighbouring options that share it. */
  section?: string;
  /** One-line description, shown as the option's tooltip and below the list while it is chosen. */
  description?: string;
}
