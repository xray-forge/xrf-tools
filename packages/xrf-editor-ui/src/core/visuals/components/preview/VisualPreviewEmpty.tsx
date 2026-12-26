import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ErrorState } from "@xrf/ui/layout/error-state";
import { cn } from "@xrf/ui/theme";
import { ReactElement } from "react";

interface IVisualPreviewEmptyProps extends BaseComponentProps {
  /** Error of the last open; absent when it did not fail. */
  error?: string;
  /** Repeats the failed open; absent when the tool cannot. */
  onRetry?: () => void;
}

/**
 * Cover of a viewport without a model, for no visual open or a failed open.
 */
export function VisualPreviewEmpty({
  "data-testid": dataTestId,
  id,
  className,
  error,
  onRetry,
}: IVisualPreviewEmptyProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("absolute inset-0 flex surface-content", className)}>
      {error ? (
        <ErrorState title={"Could not open this visual"} description={error} onRetry={onRetry} />
      ) : (
        <EmptyState title={"No visual open"} description={"Pick a model from the tree to preview it."} />
      )}
    </div>
  );
}
