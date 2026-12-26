import { ProgressUnit } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

/**
 * Time and work of one phase of a run.
 */
export interface IJobPhase {
  id: string;
  /** Milliseconds this phase was the innermost one reporting. */
  duration: number;
  /** Units completed, in the phase's own unit. */
  completed: number;
  /** Unit of the count. */
  unit: ProgressUnit;
}

/**
 * Timing profile of one run, sampled from its progress channel.
 */
export interface IJobProfile {
  id: string;
  kind: string;
  /** Whether the run was already going when this window began watching. */
  isPartial: boolean;
  /** Whether the run has ended, as this window saw it. */
  isFinished: boolean;
  /** Number of progress messages received. */
  samples: number;
  /** Run duration at the last report, in milliseconds. */
  duration: number;
  /** Phases in the order they were first entered. */
  phases: Array<IJobPhase>;
  /** Highest rate of the innermost scope between two reports, in units per second. */
  peakRate: number;
  /** Unit of the peak rate. */
  peakUnit: Nullable<ProgressUnit>;
  /** Longest time without progress, in milliseconds. */
  longestStall: number;
}
