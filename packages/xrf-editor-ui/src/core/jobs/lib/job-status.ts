import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";
import { JobOutcome } from "@xrf/ipc/types/xrf-job";

/** How a job's status is painted, in the palette the rest of the tool uses for the same meanings. */
export type TJobStatusColor = "success.main" | "error.main" | "text.secondary";

/** A stopped run is neutral, as every notice reports one: nothing went wrong, and what it wrote stands. */
const OUTCOME_COLORS: Record<JobOutcome, TJobStatusColor> = {
  completed: "success.main",
  cancelled: "text.secondary",
  failed: "error.main",
};

/** What a job's status reads as, and how it is painted. */
export interface IJobStatus {
  label: string;
  color: TJobStatusColor;
}

/**
 * What to call where a job is: running, stopping, or how it ended.
 *
 * @param job - Job as the listing describes it.
 * @returns Its status and the colour to paint it.
 */
export function describeJobStatus(job: JobDescription): IJobStatus {
  if (job.outcome === null) {
    return { label: job.isCancelRequested ? "stopping" : "running", color: "text.secondary" };
  }

  return { label: job.outcome, color: OUTCOME_COLORS[job.outcome] };
}
