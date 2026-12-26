import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";
import { JobOutcome } from "@xrf/ipc/types/xrf-job";

/**
 * Palette colour of a job status.
 */
export type TJobStatusColor = "success.main" | "error.main" | "text.secondary";

/**
 * Colour of each outcome; a cancelled run is neutral, since nothing went wrong.
 */
const OUTCOME_COLORS: Record<JobOutcome, TJobStatusColor> = {
  completed: "success.main",
  cancelled: "text.secondary",
  failed: "error.main",
};

/**
 * Label and colour of a job status.
 */
export interface IJobStatus {
  label: string;
  color: TJobStatusColor;
}

/**
 * Describes a job as running, stopping, or by how it ended.
 *
 * @param job - Job as the backend lists it.
 * @returns Its label and colour.
 */
export function describeJobStatus(job: JobDescription): IJobStatus {
  if (job.outcome === null) {
    return { label: job.isCancelRequested ? "stopping" : "running", color: "text.secondary" };
  }

  return { label: job.outcome, color: OUTCOME_COLORS[job.outcome] };
}
