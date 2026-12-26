import { Nullable } from "@xrf/types";

/**
 * Decides when queued records are due to be sent.
 *
 * A send is due after an interval, at once when requested, or at once for a severe line, at most once per interval.
 */
export class LogFlushSchedule {
  private readonly interval: number;
  private readonly onDue: () => void;

  private timer: Nullable<ReturnType<typeof setTimeout>> = null;
  /** Time of the last hurried send, on the monotonic clock. */
  private hurriedAt: number = -Infinity;
  private due: boolean = false;

  /**
   * @param interval - Milliseconds a line waits, and the least time between two hurried sends.
   * @param onDue - Called when the interval passes and a send becomes due.
   */
  public constructor(interval: number, onDue: () => void) {
    this.interval = interval;
    this.onDue = onDue;
  }

  /**
   * Returns whether a send is due.
   */
  public get isDue(): boolean {
    return this.due;
  }

  /**
   * Makes a send due at once.
   */
  public markDue(): void {
    this.due = true;
  }

  /**
   * Makes a send due at once, or after the interval when one was already hurried within it.
   */
  public hurry(): void {
    const now: number = performance.now();

    if (now - this.hurriedAt >= this.interval) {
      this.hurriedAt = now;
      this.due = true;
    } else {
      this.wait();
    }
  }

  /**
   * Starts the interval, unless it already runs or a send is due.
   */
  public wait(): void {
    if (this.timer !== null || this.due) {
      return;
    }

    this.timer = setTimeout(() => {
      this.timer = null;
      this.due = true;
      this.onDue();
    }, this.interval);
  }

  /**
   * Clears the due send and the running interval.
   */
  public reset(): void {
    this.due = false;

    if (this.timer !== null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }
}
