import { ILogFlushWaiter } from "#/log-forwarder/log-flush-waiters.types";

/**
 * Pending flushes, each settled once every record up to its number has left the queue.
 */
export class LogFlushWaiters {
  private waiters: Array<ILogFlushWaiter> = [];

  /**
   * Waits until a record and every one before it have left.
   *
   * @param sequence - Number of the last record to wait for.
   * @returns Resolves when {@link settle} reaches that record.
   */
  public wait(sequence: number): Promise<void> {
    return new Promise((resolve: () => void) => {
      this.waiters.push({ sequence, resolve });
    });
  }

  /**
   * Settles each flush whose records have all left.
   *
   * @param doneThrough - Number of the last record that left together with every one before it.
   */
  public settle(doneThrough: number): void {
    if (this.waiters.length === 0) {
      return;
    }

    const pending: Array<ILogFlushWaiter> = [];

    for (const waiter of this.waiters) {
      if (waiter.sequence <= doneThrough) {
        waiter.resolve();
      } else {
        pending.push(waiter);
      }
    }

    this.waiters = pending;
  }
}
