import { Nullable } from "@xrf/types";

import { LogFlushSchedule } from "#/log-forwarder/log-flush-schedule";
import { LogFlushWaiters } from "#/log-forwarder/log-flush-waiters";
import { ILogForwarderLimits, TLogBatchSender } from "#/log-forwarder/log-forwarder.types";
import { LogLevelFilter } from "#/log-forwarder/log-level-filter";
import { LogQueue } from "#/log-forwarder/log-queue";
import { ILogBatch } from "#/log-forwarder/log-queue.types";
import { LOG_LEVEL_RANK } from "#/log-level-rank";
import { LogTextWriter } from "#/log-text/log-text-writer";
import { ELogLevel, ILogSink } from "#/logger.types";

/**
 * Forwards logged lines to a sender in batches.
 *
 * Each line is serialized and stamped as it is written, then waits in a bounded queue. One send is in flight at a time.
 * A batch is sent when the flush interval passes, when a full batch waits, on {@link LogForwarder.flush}, or at once
 * for a warning or an error, at most once per interval.
 *
 * Every line is kept and nothing is sent until {@link LogForwarder.setLevel} is first called; the queue is then
 * filtered and sent.
 *
 * Past the queue's bound the oldest records are dropped, and the next batch opens with a warning that counts them. With
 * nothing else waiting, the warning is sent alone. The count is lost only when a warning sent alone fails, or when the
 * level filters warnings out. A failed send is reported on the console.
 */
export class LogForwarder implements ILogSink {
  /** Limits used where the constructor receives none. */
  public static readonly DEFAULT_LIMITS: Readonly<ILogForwarderLimits> = {
    batchSize: 512,
    queueSize: 8_192,
    queueBytes: 8 * 1_024 * 1_024,
    flushInterval: 250,
    messageLength: LogTextWriter.MAX_LENGTH,
  };

  /** Scope of the forwarder's own lines: the dropped-records warning and a failed send. */
  public static readonly SCOPE: string = "log-forwarder";

  /**
   * Returns whether a line hurries a send, which a warning or an error does.
   *
   * @param level - Severity of the line.
   */
  private static isUrgent(level: ELogLevel): boolean {
    return LOG_LEVEL_RANK[level] <= LOG_LEVEL_RANK[ELogLevel.WARN];
  }

  private readonly send: TLogBatchSender;
  private readonly limits: ILogForwarderLimits;
  private readonly queue: LogQueue;
  private readonly schedule: LogFlushSchedule;
  private readonly filter: LogLevelFilter = new LogLevelFilter();
  private readonly waiters: LogFlushWaiters = new LogFlushWaiters();

  /** Number of the first record in the send in flight, or null when none is. */
  private sendingFrom: Nullable<number> = null;

  /**
   * @param send - Sends one batch, awaited before the next. It must not log through a `Logger`, whose line would come
   *   back to this forwarder.
   * @param limits - Overrides of {@link LogForwarder.DEFAULT_LIMITS}.
   * @throws {RangeError} When the batch size is below one.
   */
  public constructor(send: TLogBatchSender, limits: Partial<ILogForwarderLimits> = {}) {
    this.send = send;
    this.limits = { ...LogForwarder.DEFAULT_LIMITS, ...limits };

    if (!(this.limits.batchSize >= 1)) {
      throw new RangeError(`A log batch must carry at least one record, not ${this.limits.batchSize}`);
    }

    this.queue = new LogQueue({ records: this.limits.queueSize, bytes: this.limits.queueBytes }, LogForwarder.SCOPE);
    this.schedule = new LogFlushSchedule(this.limits.flushInterval, () => this.sendNextBatch());
  }

  public write(level: ELogLevel, scope: string, args: ReadonlyArray<unknown>): void {
    if (!this.filter.passes(level)) {
      return;
    }

    this.queue.push({ level, scope, time: Date.now(), message: LogTextWriter.write(args, this.limits.messageLength) });
    this.scheduleSend(level);
  }

  /**
   * Sets the most verbose level kept, removes queued records below it and sends the rest.
   *
   * Removed records are not counted as dropped.
   *
   * @param level - Most verbose level kept, or null to keep nothing.
   */
  public setLevel(level: Nullable<ELogLevel>): void {
    this.filter.set(level);
    this.queue.keepPassing(this.filter);
    this.scheduleSend(this.queue.mostSevere);
  }

  /**
   * Sends everything queued without waiting for the flush interval.
   *
   * @returns Resolves once every record queued at the call was sent or dropped, which needs the level to be set.
   */
  public flush(): Promise<void> {
    const flushed: Promise<void> = this.waiters.wait(this.queue.lastWritten);

    if (this.filter.isKnown) {
      this.schedule.markDue();
    }

    this.scheduleSend(null);

    return flushed;
  }

  /**
   * Settles finished flushes, then sends a batch if one is due or starts the interval while anything waits.
   *
   * Nothing is sent before the level is known.
   *
   * @param queued - Most severe level just queued, which hurries a send when urgent, or null when none was.
   */
  private scheduleSend(queued: Nullable<ELogLevel>): void {
    // Every record before the oldest pending one has left. The send in flight holds that one, or else the queue does.
    this.waiters.settle((this.sendingFrom ?? this.queue.firstWaiting) - 1);

    if (!this.filter.isKnown) {
      return;
    }

    if (this.queue.isEmpty) {
      return this.schedule.reset();
    }

    if (queued !== null && LogForwarder.isUrgent(queued)) {
      this.schedule.hurry();
    }

    if (this.queue.length >= this.limits.batchSize) {
      this.schedule.markDue();
    }

    if (this.schedule.isDue) {
      this.sendNextBatch();
    } else {
      this.schedule.wait();
    }
  }

  /**
   * Sends the next batch when one is due and none is in flight.
   */
  private sendNextBatch(): void {
    if (this.sendingFrom !== null || !this.schedule.isDue) {
      return;
    }

    this.schedule.reset();

    const batch: Nullable<ILogBatch> = this.queue.take(this.limits.batchSize);

    if (batch === null) {
      return;
    }

    this.sendingFrom = batch.firstSequence;

    // Records left over from a due send are due as well, so they follow once this one settles.
    if (this.queue.length > 0) {
      this.schedule.markDue();
    }

    let sending: Promise<unknown>;

    try {
      sending = this.send(batch.records);
    } catch (error: unknown) {
      sending = Promise.reject(error);
    }

    sending.then(
      () => this.onSettled(),
      (error: unknown) => {
        this.queue.countLost(batch);
        console.error(`[${LogForwarder.SCOPE}] Cannot send ${batch.records.length} records, dropping them:`, error);
        this.onSettled();
      }
    );
  }

  private onSettled(): void {
    this.sendingFrom = null;
    this.scheduleSend(null);
  }
}
