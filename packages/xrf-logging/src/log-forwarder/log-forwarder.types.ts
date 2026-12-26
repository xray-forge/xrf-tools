import { ELogLevel } from "#/logger.types";

/**
 * Logged line as it is forwarded, serialized when it was logged because its values may change before it is sent.
 */
export interface ILogRecord {
  level: ELogLevel;
  /** Prefix of the logger that wrote it. */
  scope: string;
  /** Time it was logged, in whole milliseconds since the Unix epoch. */
  time: number;
  /** Its values as one text, capped in length. */
  message: string;
}

/**
 * Sends one batch of records, in order.
 *
 * @param records - At most the forwarder's batch size, oldest first.
 * @returns Resolves once the batch is kept; a rejection means it was lost.
 */
export type TLogBatchSender = (records: Array<ILogRecord>) => Promise<unknown>;

/**
 * Limits on what a forwarder holds and how often it sends.
 */
export interface ILogForwarderLimits {
  /**
   * Most records one send carries, the dropped-records warning included. It must not exceed what the receiver takes.
   */
  batchSize: number;
  /** Most records waiting to be sent; past it the oldest are dropped. */
  queueSize: number;
  /**
   * Most bytes of text waiting to be sent, at two bytes per UTF-16 unit; past it the oldest records are dropped.
   */
  queueBytes: number;
  /** Milliseconds a line waits for its batch, and the least time between two hurried sends. */
  flushInterval: number;
  /** Most characters of one record's text before it is cut and marked as cut. */
  messageLength: number;
}
