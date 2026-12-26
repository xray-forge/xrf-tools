import { Nullable } from "@xrf/types";

import { ILogRecord } from "#/log-forwarder/log-forwarder.types";
import { LogLevelFilter } from "#/log-forwarder/log-level-filter";
import { ILogBatch, ILogQueueBound, IQueuedLogRecord } from "#/log-forwarder/log-queue.types";
import { LOG_LEVEL_RANK } from "#/log-level-rank";
import { ELogLevel } from "#/logger.types";

/**
 * Records waiting to be sent, oldest first, numbered in the order they were written.
 *
 * The queue is bounded by record count and by the bytes of their text. Past either bound the oldest records are dropped
 * in amortized constant time, and the next batch opens with a warning that counts them.
 */
export class LogQueue {
  /**
   * Returns the bytes a record's text takes, at two per UTF-16 unit.
   *
   * @param record - Record to weigh.
   */
  private static weigh(record: ILogRecord): number {
    return record.message.length * 2;
  }

  private readonly bound: ILogQueueBound;
  private readonly scope: string;

  /** Records, waiting from {@link head} on; the ones before it have left and stay until compacted. */
  private entries: Array<IQueuedLogRecord> = [];
  /** Index of the oldest record still waiting. */
  private head: number = 0;
  /** Bytes of the waiting records' text. */
  private bytes: number = 0;
  private lastSequence: number = 0;
  /** Number of records dropped since the last batch. */
  private dropped: number = 0;
  /** Time the oldest dropped record was logged, or infinity when none was dropped. */
  private droppedSince: number = Infinity;

  /**
   * @param bound - Limits on the waiting records.
   * @param scope - Scope of the dropped-records warning.
   */
  public constructor(bound: ILogQueueBound, scope: string) {
    this.bound = bound;
    this.scope = scope;
  }

  /**
   * Returns the number of waiting records.
   */
  public get length(): number {
    return this.entries.length - this.head;
  }

  /**
   * Returns whether nothing is left to send, neither a record nor a dropped-records warning.
   */
  public get isEmpty(): boolean {
    return this.length === 0 && this.dropped === 0;
  }

  /**
   * Returns the number of the last record written, sent or not.
   */
  public get lastWritten(): number {
    return this.lastSequence;
  }

  /**
   * Returns the number of the oldest waiting record, or of the next one written when none waits.
   */
  public get firstWaiting(): number {
    return this.length > 0 ? this.entries[this.head].sequence : this.lastSequence + 1;
  }

  /**
   * Returns the most severe level waiting, or null when no record waits.
   */
  public get mostSevere(): Nullable<ELogLevel> {
    let level: Nullable<ELogLevel> = null;

    for (let index: number = this.head; index < this.entries.length; index += 1) {
      const next: ELogLevel = this.entries[index].record.level;

      if (level === null || LOG_LEVEL_RANK[next] < LOG_LEVEL_RANK[level]) {
        level = next;
      }
    }

    return level;
  }

  /**
   * Adds a record, dropping the oldest while the queue is over its bound.
   *
   * The newest record is always kept, even when it exceeds the byte bound alone.
   *
   * @param record - Record to send.
   */
  public push(record: ILogRecord): void {
    this.lastSequence += 1;
    this.entries.push({ sequence: this.lastSequence, record });
    this.bytes += LogQueue.weigh(record);

    while (this.length > 1 && (this.length > this.bound.records || this.bytes > this.bound.bytes)) {
      const oldest: ILogRecord = this.entries[this.head].record;

      this.countDropped(1, oldest.time);
      this.bytes -= LogQueue.weigh(oldest);
      this.head += 1;
    }

    this.compact();
  }

  /**
   * Removes the records a filter rejects, without counting them as dropped.
   *
   * The count of dropped records is cleared only when the filter rejects warnings too.
   *
   * @param filter - Levels to keep.
   */
  public keepPassing(filter: LogLevelFilter): void {
    this.entries = this.entries.filter(
      (it: IQueuedLogRecord, index: number) => index >= this.head && filter.passes(it.record.level)
    );
    this.head = 0;
    this.bytes = this.entries.reduce((sum: number, it: IQueuedLogRecord) => sum + LogQueue.weigh(it.record), 0);

    if (!filter.passes(ELogLevel.WARN)) {
      this.dropped = 0;
      this.droppedSince = Infinity;
    }
  }

  /**
   * Takes the oldest records to send together.
   *
   * The dropped-records warning takes one place in the batch, so a batch of one carries it alone.
   *
   * @param size - Most records the batch carries, the warning included; at least one.
   * @returns The batch, or null when nothing is left to send.
   */
  public take(size: number): Nullable<ILogBatch> {
    if (this.isEmpty) {
      return null;
    }

    const carried: number = this.dropped;
    const firstSequence: number = this.firstWaiting;
    const end: number = Math.min(this.head + size - (carried > 0 ? 1 : 0), this.entries.length);
    const taken: Array<IQueuedLogRecord> = this.entries.slice(this.head, end);
    const records: Array<ILogRecord> = taken.map((it: IQueuedLogRecord) => it.record);

    if (carried > 0) {
      records.unshift(this.describeDropped(carried));
    }

    this.head = end;
    this.bytes -= taken.reduce((sum: number, it: IQueuedLogRecord) => sum + LogQueue.weigh(it.record), 0);
    this.dropped = 0;
    this.droppedSince = Infinity;
    this.compact();

    return { records, firstSequence, queued: taken.length, lostOnFailure: carried + taken.length };
  }

  /**
   * Counts a batch whose send failed as dropped, so the next warning includes it.
   *
   * A batch that carried only the warning is not counted, or a sender that always fails would receive it forever.
   *
   * @param batch - Batch that was lost.
   */
  public countLost(batch: ILogBatch): void {
    if (batch.queued === 0) {
      return;
    }

    this.countDropped(batch.lostOnFailure, batch.records[0].time);
  }

  /**
   * Adds dropped records to the count the next warning reports.
   *
   * @param count - Number of records dropped.
   * @param since - Time the oldest of them was logged.
   */
  private countDropped(count: number, since: number): void {
    this.dropped += count;
    this.droppedSince = Math.min(this.droppedSince, since);
  }

  /**
   * Creates the warning that counts dropped records.
   *
   * It carries the oldest dropped record's time, so the batch stays in time order.
   *
   * @param count - Number of records dropped since the last batch.
   */
  private describeDropped(count: number): ILogRecord {
    return {
      level: ELogLevel.WARN,
      scope: this.scope,
      time: this.droppedSince,
      message: `${count} ${count === 1 ? "record" : "records"} dropped: the queue overflowed or a send failed`,
    };
  }

  /**
   * Frees the records before the head once they are at least half of the entries, which keeps the cost per drop
   * constant.
   */
  private compact(): void {
    if (this.head * 2 >= this.entries.length) {
      this.entries = this.entries.slice(this.head);
      this.head = 0;
    }
  }
}
