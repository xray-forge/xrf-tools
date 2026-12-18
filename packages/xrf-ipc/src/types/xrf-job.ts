// Auto-generated rust bindings. Do not edit it manually.

/**
 * How a job stopped, carried by whatever result the operation reports.
 *
 * A cancelled run answers with a result rather than an error: it wrote files, and a caller that is only told "stopped"
 * cannot say which ones. Each operation puts this on its own result type instead of the type becoming a sum, so the
 * callers that can never be cancelled — the CLI among them — are not forced through a discriminant they gain nothing
 * from. The trade is that a `Cancelled` result carries the same fields as a completed one, so its counts describe what
 * happened before the stop and nothing downstream may read them as a finished total.
 */
export enum EJobOutcome {
  /** The operation ran to the end of its work. */
  COMPLETED = "completed",
  /** The operation stopped at a safe boundary because it was asked to. */
  CANCELLED = "cancelled",
  /**
   * The run ended in an error or a panic. Only the host that ran the job records it: an operation that fails returns
   * its error instead of a result carrying this.
   */
  FAILED = "failed",
}

/** Every `EJobOutcome` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type JobOutcome = `${EJobOutcome}`;

/**
 * One snapshot of a running job, as it crosses to whoever is watching.
 *
 * The whole active stack rather than the deepest scope, because a reader showing two bars needs both at the same
 * instant. Two snapshots taken a moment apart would let the outer bar describe a phase the inner one has left.
 *
 * It carries no job identity and no wall-clock timestamp. Identity belongs to whoever addressed the job — repeating
 * it in every update would make the payload the second place it can be wrong — and elapsed time is measured from a
 * monotonic start, so a clock adjustment mid-run cannot make a job appear to run backwards.
 */
export type JobProgress = {
  /** The active stack, outermost first. Never empty while a job is reporting. */
  scopes: Array<ProgressScope>;
  /** How long the job has been running, preparation included. */
  duration: number;
  /**
   * What the job is on right now, where saying so is meaningful.
   *
   * Replaced by the next snapshot and never accumulated: this is a line on screen, not a log. An operation running
   * its units across a pool leaves it empty, because naming one arbitrary worker's entry reads as thrashing rather
   * than as progress.
   */
  detail: string | null;
};

/**
 * A named stretch of a job's work and when it ran, by the job's own clock: a span, as a trace records one.
 *
 * Spans run beside each other where the work does, so a job's spans may add up to more than the job.
 */
export type JobSpan = {
  name: string;
  /** When it started, from the job's start. */
  start: number;
  /** How long it ran. */
  duration: number;
};

/** One scope of an active job's progress, as reported. */
export type ProgressScope = {
  /** Stable machine identity, declared as a constant beside the operation that enters it, and what a reader shows. */
  id: string;
  completed: number;
  /** Absent where the work cannot be counted before it is done. */
  total: number | null;
  unit: ProgressUnit;
};

/**
 * What a scope's counts are counting.
 *
 * Carried rather than inferred because entry counts mislead where entry sizes do not agree: an archive whose last two
 * hundred entries are scope meshes sits at ninety-nine per cent for a third of its run. A reader that cannot tell a
 * count of things from a count of bytes has to hardcode per-operation knowledge to render either one.
 */
export enum EProgressUnit {
  /** Discrete things: files, entries, checks, volumes. */
  ITEMS = "items",
  /** Bytes, rendered through the reader's own size formatting. */
  BYTES = "bytes",
}

/** Every `EProgressUnit` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ProgressUnit = `${EProgressUnit}`;
