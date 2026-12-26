import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode } from "react";

import { BaseComponentProps } from "#/element-types";
import { DelayedProgress } from "#/layout/delayed-progress";
import { EmptyState } from "#/layout/empty-state";
import { ErrorState } from "#/layout/error-state";

export interface IContentStateProps<T> extends BaseComponentProps {
  /** Value to show, or null when there is none; a value held through a reload stays on screen. */
  value: Nullable<T>;
  /** Whether a read is running, shown only while there is no value. */
  isLoading?: boolean;
  /** Failure of the last read, which replaces even a held value. */
  error?: Nullable<Error>;
  /** Label of the pending read. */
  loadingLabel?: string;
  errorTitle: string;
  /** Repeats the failed read; omit it when the surface cannot retry. */
  onRetry?: () => void;
  /** Title shown when a finished read found nothing. */
  emptyTitle: string;
  emptyDescription: string;
  /** Renders the value; `className`, `id` and the other element props apply only to the states shown without one. */
  children: (value: T) => ReactNode;
}

/**
 * Content of one read, or its failed, pending or empty state.
 */
export function ContentState<T>({
  "data-testid": dataTestId,
  id,
  className,
  value,
  isLoading = false,
  error = null,
  loadingLabel,
  errorTitle,
  onRetry,
  emptyTitle,
  emptyDescription,
  children,
}: IContentStateProps<T>): ReactElement {
  if (error) {
    return (
      <ErrorState
        data-testid={dataTestId}
        id={id}
        className={className}
        title={errorTitle}
        description={error.message}
        onRetry={onRetry}
      />
    );
  }

  if (value !== null) {
    return <>{children(value)}</>;
  }

  if (isLoading) {
    return <DelayedProgress data-testid={dataTestId} id={id} className={className} label={loadingLabel} />;
  }

  return (
    <EmptyState
      data-testid={dataTestId}
      id={id}
      className={className}
      title={emptyTitle}
      description={emptyDescription}
    />
  );
}
