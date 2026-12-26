import { formatDuration } from "@xrf/format";
import { ProgressScope } from "@xrf/ipc/types/xrf-job";
import { Button } from "@xrf/ui/button";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { LinearProgress } from "@xrf/ui/feedback";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { IJobState } from "@/core/jobs/lib";
import { describeActiveProgress, RENDERED_PROGRESS_SCOPES } from "@/core/jobs/lib/progress-format";

import { JobProgressScope } from "./JobProgressScope";

interface IJobProgressViewProps extends BaseComponentProps {
  job: IJobState;
  /** Cancels the job; omitted where the job is only watched. */
  onCancel?: (id: string) => void;
}

/**
 * Progress of a running job: its scopes as bars, the current item and a cancel button.
 *
 * Renders before the first snapshot arrives, so a started job shows at once.
 */
export function JobProgressView({
  "data-testid": dataTestId,
  id,
  className,
  job,
  onCancel,
}: IJobProgressViewProps): ReactElement {
  const scopes: Array<ProgressScope> = job.progress?.scopes ?? [];
  const detail: string = describeActiveProgress(job.progress);

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex w-full flex-col gap-2", className)}>
      {scopes.length ? (
        scopes
          .slice(0, RENDERED_PROGRESS_SCOPES)
          .map((scope: ProgressScope) => <JobProgressScope key={scope.id} scope={scope} />)
      ) : (
        <LinearProgress variant={"indeterminate"} />
      )}

      <div className={"flex items-center justify-between gap-2"}>
        <div className={"min-w-0"}>
          <Typography variant={"caption"} color={"text.secondary"} noWrap={true} title={detail}>
            {detail}
          </Typography>
        </div>

        <div className={"flex shrink-0 items-center gap-2"}>
          <Typography variant={"caption"} color={"text.secondary"}>
            {formatDuration(job.progress?.duration ?? 0)}
          </Typography>

          {onCancel ? (
            <Button size={"small"} color={"inherit"} disabled={job.isCancelRequested} onClick={() => onCancel(job.id)}>
              {job.isCancelRequested ? "Stopping" : "Cancel"}
            </Button>
          ) : null}
        </div>
      </div>
    </div>
  );
}
