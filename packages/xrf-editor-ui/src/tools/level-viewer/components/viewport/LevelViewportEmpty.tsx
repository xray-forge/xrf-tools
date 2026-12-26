import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

interface ILevelViewportEmptyProps extends BaseComponentProps {
  /** Reason the last open failed; omitted when nothing failed. */
  error?: string;
  onRetry?: () => void;
}

/**
 * Placeholder over the viewport while no level is open, or the error of a failed open.
 */
export function LevelViewportEmpty({
  "data-testid": dataTestId = "level-viewport-empty",
  id,
  className,
  error,
  onRetry,
}: ILevelViewportEmptyProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("absolute inset-0 flex surface-content", className)}>
      {error ? (
        <ErrorState title={"Could not open this level"} description={error} onRetry={onRetry} />
      ) : (
        <EmptyState title={"No level open"} description={"Pick a level from a game root to fly it."} />
      )}
    </div>
  );
}
