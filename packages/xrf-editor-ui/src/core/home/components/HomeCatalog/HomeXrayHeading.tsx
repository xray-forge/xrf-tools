import { BaseComponentProps } from "@xrf/ui/element-types";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

/**
 * Heading above the groups of X-Ray tools, which end the catalog in either view.
 */
export function HomeXrayHeading({
  "data-testid": dataTestId = "home-xray-heading",
  id,
  className,
}: BaseComponentProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex min-w-0 items-baseline gap-2", className)}>
      <Typography component={"h2"} variant={"h6"} className={"text-text-primary"}>
        X-Ray
      </Typography>

      <Typography variant={"body2"} className={"text-text-secondary"}>
        Only for games on the X-Ray engine
      </Typography>
    </div>
  );
}
