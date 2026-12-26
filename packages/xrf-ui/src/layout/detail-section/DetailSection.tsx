import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { cn } from "#/theme";
import { Typography } from "#/typography";

export interface IDetailSectionProps extends BaseComponentProps {
  title: string;
  /** One sentence on what the section covers and leaves out; omit it when the title says enough. */
  description?: string;
  /** Current total, ratio or count of the section, shown opposite the title. */
  fact?: Nullable<string>;
  /** Control of this section, such as a choice of the measurement that orders its rows. */
  action?: ReactNode;
  /** Content under the heading; omit it when the heading only introduces the rows below. */
  children?: ReactNode;
}

/**
 * Titled block of detail with an optional description, fact and control.
 */
export function DetailSection({
  "data-testid": dataTestId = "detail-section",
  className,
  id,
  title,
  description,
  fact = null,
  action,
  children,
}: IDetailSectionProps): ReactElement {
  const hasDetail: boolean = Boolean(description || action);

  return (
    <div data-testid={dataTestId} className={className} id={id}>
      <div className={cn("flex items-baseline justify-between gap-2", children && !hasDetail ? "mb-2" : null)}>
        <Typography className={"text-text-primary"} variant={"subtitle2"}>
          {title}
        </Typography>

        {fact ? (
          <Typography className={"shrink-0 text-text-secondary"} variant={"caption"}>
            {fact}
          </Typography>
        ) : null}
      </div>

      {hasDetail ? (
        <div className={cn("flex items-center justify-between gap-2", children ? "mb-2" : null)}>
          {description ? (
            <Typography className={"text-text-secondary"} variant={"caption"}>
              {description}
            </Typography>
          ) : null}

          {action ? <div className={"shrink-0"}>{action}</div> : null}
        </div>
      ) : null}

      {children}
    </div>
  );
}
