import { Optional } from "@xrf/types";
import { ReactElement, ReactNode, useId } from "react";

import { ListSubheader } from "#/list";

interface IChoiceListFormRowSectionProps {
  /** Heading over the options; undefined draws none. */
  label: Optional<string>;
  children: ReactNode;
}

/**
 * Run of a choice list's options, grouped under its heading if it has one.
 */
export function ChoiceListFormRowSection({ label, children }: IChoiceListFormRowSectionProps): ReactElement {
  const headingId: string = useId();

  if (label === undefined) {
    return <>{children}</>;
  }

  return (
    // The divider above every group but the first is separate from the heading, so it scrolls away while the heading
    // sticks.
    <li role={"presentation"} className={"border-divider [&:not(:first-child)]:border-t"}>
      <ul role={"group"} aria-labelledby={headingId} className={"p-0"}>
        <ListSubheader
          id={headingId}
          className={"border-b border-divider text-xs leading-7 font-semibold tracking-wider uppercase"}
        >
          {label}
        </ListSubheader>

        {children}
      </ul>
    </li>
  );
}
