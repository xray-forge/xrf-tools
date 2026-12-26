import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IEmptyListingProps extends BaseComponentProps {
  /** One line saying what is absent and why. */
  label: string;
}

/**
 * Message shown in place of a searchable listing's rows, centred in their column.
 */
export function EmptyListing({
  "data-testid": dataTestId = "empty-listing",
  id,
  className,
  label,
}: IEmptyListingProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("p-4 text-center", className)}>
      <Typography className={"text-text-secondary"} variant={"body2"}>
        {label}
      </Typography>
    </div>
  );
}
