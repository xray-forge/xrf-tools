import { ProgressScope } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";
import { LinearProgress } from "@xrf/ui/feedback";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

import { formatProgressCounts, toProgressPercent } from "@/core/jobs/lib/progress-format";

export interface IJobProgressScopeProps {
  scope: ProgressScope;
}

/**
 * One scope of a job's progress, as a labelled bar.
 */
export function JobProgressScope({ scope }: IJobProgressScopeProps): ReactElement {
  const percent: Nullable<number> = toProgressPercent(scope);

  return (
    <div>
      <div className={"flex justify-between gap-2"}>
        <Typography variant={"caption"} color={"text.secondary"}>
          {scope.id}
        </Typography>

        <Typography variant={"caption"} color={"text.secondary"}>
          {formatProgressCounts(scope)}
        </Typography>
      </div>

      <LinearProgress variant={percent === null ? "indeterminate" : "determinate"} value={percent ?? undefined} />
    </div>
  );
}
