import { Optional } from "@xrf/types";

import { IChoiceListFormRowOption } from "./choice-list-form-row-option";

/**
 * Run of neighbouring options that share a heading or have none.
 */
export interface IChoiceListFormRowSection<T extends string> {
  label: Optional<string>;
  options: Array<IChoiceListFormRowOption<T>>;
}

/**
 * Groups options into runs of neighbours that share a section.
 *
 * @param options - Options to show, in display order.
 * @returns Runs in the same order; a section that recurs later starts another run.
 */
export function toChoiceListFormRowSections<T extends string>(
  options: ReadonlyArray<IChoiceListFormRowOption<T>>
): ReadonlyArray<IChoiceListFormRowSection<T>> {
  const sections: Array<IChoiceListFormRowSection<T>> = [];

  for (const option of options) {
    const last: Optional<IChoiceListFormRowSection<T>> = sections.at(-1);

    if (last && last.label === option.section) {
      last.options.push(option);
    } else {
      sections.push({ label: option.section, options: [option] });
    }
  }

  return sections;
}
