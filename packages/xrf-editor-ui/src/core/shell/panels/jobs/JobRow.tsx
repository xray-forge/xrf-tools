import { formatDuration } from "@xrf/format";
import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";
import { ProgressScope } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { Button } from "@xrf/ui/button";
import { LinearProgress } from "@xrf/ui/feedback";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { findJobKind, IJobKindDescriptor } from "@/core/jobs/lib";
import { describeJobStatus, IJobStatus } from "@/core/jobs/lib/job-status";
import { formatProgressCounts, toProgressPercent } from "@/core/jobs/lib/progress-format";

export interface IJobRowProps {
  job: JobDescription;
  onCancel: (id: string) => void;
}

/**
 * Row of one job, running or finished, with its status, progress, duration, error and lease keys.
 *
 * The lease keys show why another run was refused.
 */
export function JobRow({ job, onCancel }: IJobRowProps): ReactElement {
  const described: Nullable<IJobKindDescriptor> = findJobKind(job.kind);
  const active: Nullable<ProgressScope> = job.progress?.scopes.at(-1) ?? null;
  const percent: Nullable<number> = active ? toProgressPercent(active) : null;
  const status: IJobStatus = describeJobStatus(job);

  return (
    <div className={"flex flex-col gap-1 px-3 py-2"}>
      <div className={"flex items-baseline justify-between gap-2"}>
        <Typography variant={"body2"} noWrap={true}>
          {described?.label ?? job.kind}
        </Typography>

        <Typography className={"shrink-0"} variant={"caption"} sx={{ color: status.color }}>
          {status.label}
        </Typography>
      </div>

      {job.outcome ? null : (
        <LinearProgress variant={percent === null ? "indeterminate" : "determinate"} value={percent ?? undefined} />
      )}

      <div className={"flex items-center justify-between gap-2"}>
        <Typography variant={"caption"} color={"text.secondary"} noWrap={true}>
          {active ? `${active.id} ${formatProgressCounts(active)}` : job.kind}
        </Typography>

        <div className={"flex shrink-0 items-center gap-2"}>
          <Typography variant={"caption"} color={"text.secondary"}>
            {formatDuration(job.duration)}
          </Typography>

          {job.outcome ? null : (
            <Button size={"small"} color={"inherit"} disabled={job.isCancelRequested} onClick={() => onCancel(job.id)}>
              {job.isCancelRequested ? "Stopping" : "Cancel"}
            </Button>
          )}
        </div>
      </div>

      {job.error ? (
        <Typography variant={"caption"} color={"error.main"}>
          {job.error}
        </Typography>
      ) : null}

      {job.leaseKeys.length ? (
        <div className={"flex flex-wrap gap-1"}>
          {job.leaseKeys.map((key: string) => (
            <Chip key={key} size={"small"} variant={"outlined"} label={key} />
          ))}
        </div>
      ) : null}
    </div>
  );
}
