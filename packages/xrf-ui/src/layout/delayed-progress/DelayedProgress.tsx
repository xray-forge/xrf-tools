import { ReactElement } from "react";

import { BaseComponentProps } from "#/element-types";
import { CircularProgress } from "#/feedback";
import { CenteredColumn } from "#/layout/centered-column";
import { cn } from "#/theme";
import { Typography } from "#/typography";

interface IDelayedProgressProps extends BaseComponentProps {
  /** Text describing the pending read, visible and announced to assistive technology. */
  label?: string;
  isOnViewport?: boolean;
}

/**
 * Progress indicator with a label that stays hidden during fast operations.
 */
export function DelayedProgress({
  "data-testid": dataTestId,
  id,
  className,
  label = "Loading…",
  isOnViewport = false,
}: IDelayedProgressProps): ReactElement {
  return (
    <CenteredColumn
      data-testid={dataTestId}
      id={id}
      className={cn("invisible animate-delayed-reveal gap-2 p-6", className)}
    >
      <CircularProgress aria-label={label} className={cn(isOnViewport && "text-viewport-accent")} />

      <Typography
        className={cn("text-text-secondary", isOnViewport ? "text-viewport-text" : null)}
        role={"status"}
        variant={"body2"}
      >
        {label}
      </Typography>
    </CenteredColumn>
  );
}
