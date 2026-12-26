import { Nullable } from "@xrf/types";
import { ReactElement, ReactNode, useCallback, useEffect } from "react";

import { JobProgressView } from "@/core/jobs/components/JobProgressView";
import { IJobState } from "@/core/jobs/lib";
import { JobOperation } from "@/core/jobs/lib/job-operation";
import { IPickerFormProps, PickerForm } from "@/core/shell/chrome/PickerForm";

export interface IJobPickerFormProps<TRequest, TResult> extends Omit<
  IPickerFormProps,
  "error" | "status" | "result" | "onSubmit"
> {
  /** Job the form starts and whose progress, failure and result it shows. */
  operation: JobOperation<TResult>;
  /**
   * Request a submit runs, or null while the fields are incomplete.
   *
   * Memoise it over exactly the values the run reads, since a new identity clears the previous result.
   */
  request: Nullable<TRequest>;
  /** Renders the result of a run, which is partial when the run was cancelled. */
  renderResult: (result: TResult) => ReactNode;
  onSubmit: (request: TRequest) => void;
}

/**
 * Picker form over one job, showing its progress, then its failure or result, also for a run found after a reload.
 *
 * Submitting is disabled without a request.
 */
export function JobPickerForm<TRequest, TResult>({
  operation,
  request,
  renderResult,
  isLoading = false,
  isSubmitDisabled = false,
  onSubmit,
  ...props
}: IJobPickerFormProps<TRequest, TResult>): ReactElement {
  const job: Nullable<IJobState> = operation.job;
  const result: Nullable<TResult> = operation.result;

  const onSubmitRequest = useCallback(() => {
    if (request !== null) {
      onSubmit(request);
    }
  }, [onSubmit, request]);

  useEffect(() => {
    operation.reset();
  }, [operation, request]);

  return (
    <PickerForm
      {...props}
      isLoading={isLoading || operation.isRunning}
      isSubmitDisabled={isSubmitDisabled || request === null}
      error={operation.error ?? undefined}
      status={job ? <JobProgressView job={job} onCancel={operation.cancel} /> : null}
      result={result === null ? null : renderResult(result)}
      onSubmit={onSubmitRequest}
    />
  );
}
