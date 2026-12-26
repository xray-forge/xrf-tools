import { ILogRecord } from "#/log-forwarder/log-forwarder.types";

/**
 * Limits on the waiting records, past which the oldest are dropped.
 */
export interface ILogQueueBound {
  /** Most records. */
  records: number;
  /** Most bytes of their text, at two per UTF-16 unit. */
  bytes: number;
}

/**
 * Record in the queue, numbered in the order it was written.
 */
export interface IQueuedLogRecord {
  sequence: number;
  record: ILogRecord;
}

/**
 * Records taken from the queue to be sent together.
 */
export interface ILogBatch {
  /** Records, oldest first, after a warning when any were dropped since the last batch. */
  records: Array<ILogRecord>;
  /** Number of the first queued record it carries, or of the next one when it carries only the warning. */
  firstSequence: number;
  /** Number of queued records it carries, without the warning. */
  queued: number;
  /** Number of records lost if its send fails: those it carries and those its warning counts. */
  lostOnFailure: number;
}
