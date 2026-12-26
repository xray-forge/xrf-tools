// Auto-generated rust bindings. Do not edit it manually.

/**
 * End state of a job, held by the operation's own result type.
 *
 * A cancelled operation returns its normal result, so the caller learns which files were written. The counts of a
 * `Cancelled` result describe the work done before the stop, not a finished total.
 */
export enum EJobOutcome {
  /** The operation ran to the end of its work. */
  COMPLETED = "completed",
  /** The operation stopped at a safe boundary because it was asked to. */
  CANCELLED = "cancelled",
  /** The run ended in an error or a panic. Only the host records it, as a failed operation returns its error instead. */
  FAILED = "failed",
}

/** Every `EJobOutcome` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type JobOutcome = `${EJobOutcome}`;

/**
 * Snapshot of a running job, sent to its watcher.
 *
 * It holds the whole active stack, so nested bars always match. It names no job, as the receiver knows which one it
 * asked about.
 */
export type JobProgress = {
  /** Active stack, outermost first; never empty in a reported snapshot. */
  scopes: Array<ProgressScope>;
  /** Time since the job started, on a monotonic clock; serialized as whole milliseconds. */
  duration: number;
  /**
   * Name of what the job is working on now, or `None`. Parallel work leaves it empty, as each worker is on another
   * entry.
   */
  detail: string | null;
};

/**
 * Named, timed part of a job's work, measured on the job's clock.
 *
 * Spans of parallel work overlap, so they may add up to more than the job.
 */
export type JobSpan = {
  name: string;
  /** Time from the job's start; serialized as whole milliseconds. */
  start: number;
  /** Length of the span; serialized as whole milliseconds. */
  duration: number;
};

/** One scope of a reported snapshot. */
export type ProgressScope = {
  /** Stable name of the phase, declared as a constant beside the operation that enters it. */
  id: string;
  completed: number;
  /** Units expected, or `None` when they cannot be counted ahead. */
  total: number | null;
  unit: ProgressUnit;
};

/** Unit of a scope's counts, so a reader can format bytes and items differently. */
export enum EProgressUnit {
  /** Files, entries, checks or other discrete things. */
  ITEMS = "items",
  /** Bytes, for work whose entries differ too much in size to count. */
  BYTES = "bytes",
}

/** Every `EProgressUnit` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ProgressUnit = `${EProgressUnit}`;
