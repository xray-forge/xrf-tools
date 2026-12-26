import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";
import { EJobOutcome, JobOutcome } from "@xrf/ipc/types/xrf-job";
import { assertExhaustive } from "@xrf/types";

/**
 * Totals of the runs of one job kind.
 */
export interface IJobKindSummary {
  kind: string;
  runs: number;
  completed: number;
  cancelled: number;
  failed: number;
  /** Milliseconds across the runs of this kind that have ended. */
  duration: number;
  /** The longest single run, in milliseconds. */
  slowest: number;
}

/**
 * Lease a running job holds, which refuses another job needing it.
 */
export interface IJobLease {
  key: string;
  /** Id of the job holding it. */
  id: string;
  kind: string;
}

/**
 * Folds the listing into one row per kind.
 *
 * @param jobs - Every job the listing described.
 * @returns One summary per kind seen, in the order the kinds first appear.
 */
export function summarizeJobKinds(jobs: ReadonlyArray<JobDescription>): Array<IJobKindSummary> {
  const summaries: Map<string, IJobKindSummary> = new Map();

  for (const job of jobs) {
    const summary: IJobKindSummary = summaries.get(job.kind) ?? {
      kind: job.kind,
      runs: 0,
      completed: 0,
      cancelled: 0,
      failed: 0,
      duration: 0,
      slowest: 0,
    };

    summary.runs += 1;

    if (job.outcome) {
      summary[outcomeField(job.outcome)] += 1;
      summary.duration += job.duration;
      summary.slowest = Math.max(summary.slowest, job.duration);
    }

    summaries.set(job.kind, summary);
  }

  return Array.from(summaries.values());
}

/**
 * Lists the leases running jobs hold.
 *
 * @param jobs - Every job the listing described.
 * @returns One entry per held key, in listing order.
 */
export function listHeldLeases(jobs: ReadonlyArray<JobDescription>): Array<IJobLease> {
  return jobs
    .filter((job: JobDescription) => job.outcome === null)
    .flatMap((job: JobDescription) => job.leaseKeys.map((key: string) => ({ key, id: job.id, kind: job.kind })));
}

/**
 * @param outcome - How a run ended.
 * @returns The summary field counting that ending.
 */
function outcomeField(outcome: JobOutcome): "completed" | "cancelled" | "failed" {
  switch (outcome) {
    case EJobOutcome.COMPLETED:
      return "completed";
    case EJobOutcome.CANCELLED:
      return "cancelled";
    case EJobOutcome.FAILED:
      return "failed";
    default:
      return assertExhaustive(outcome);
  }
}
