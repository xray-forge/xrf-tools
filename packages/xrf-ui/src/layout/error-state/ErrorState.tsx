import { ReactElement } from "react";

import { Button } from "#/button";
import { BaseComponentProps } from "#/element-types";
import { ErrorOutlineOutlinedIcon as ErrorOutlineIcon } from "#/icons/error-outline-outlined";
import { EmptyState } from "#/layout/empty-state";
import { cn } from "#/theme";

interface IErrorStateProps extends BaseComponentProps {
  title: string;
  description: string;
  /** Repeats the failed request; omit it when the surface cannot retry. */
  onRetry?: () => void;
  /** Whether to use the viewport's colours, for a failure shown over a scene rather than a panel. */
  isOnViewport?: boolean;
}

/**
 * Failure of a surface, announced as an alert, with an optional retry action.
 */
export function ErrorState({
  "data-testid": dataTestId,
  id,
  className,
  title,
  description,
  onRetry,
  isOnViewport = false,
}: IErrorStateProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("h-full w-full min-w-0", className)} role={"alert"}>
      <EmptyState
        title={title}
        description={description}
        icon={<ErrorOutlineIcon className={isOnViewport ? undefined : "text-error"} />}
        action={
          onRetry ? (
            <Button variant={"outlined"} onClick={onRetry}>
              Retry
            </Button>
          ) : undefined
        }
        isOnViewport={isOnViewport}
      />
    </div>
  );
}
