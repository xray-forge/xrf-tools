import { BoundAction, Computed, makeObservable, Observable } from "@wirestate/mobx";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

export interface IPolledCommandOptions<T> {
  /** Reads the current value; null clears the last reading, and an error keeps it. */
  read: () => Promise<Nullable<T>>;
  /** Time between reads, in milliseconds. */
  interval: number;
  /**
   * Returns whether two readings are equal, so the second notifies no observer; `Object.is` by default.
   *
   * Native reads always return a new object, so compare by content when the reading rarely changes.
   */
  equals?: (previous: T, next: T) => boolean;
}

/**
 * Native read repeated on an interval while at least one view watches it.
 *
 * All views share one poll. It pauses while the document is hidden and reads at once when shown again. The reading is
 * cleared when the last view stops watching. A failed read raises no notification, so the owner's `read` should log it.
 */
export class PolledCommand<T> {
  @Observable()
  private reading: Nullable<T> = null;

  private watchers: number = 0;

  private timer: Nullable<ReturnType<typeof setInterval>> = null;

  private isReading: boolean = false;

  /** Number of the current poll, so a read that finishes after its poll stopped is dropped. */
  private generation: number = 0;

  /** Reads once when the document is shown again. */
  private readonly onVisibilityChange = (): void => void this.poll();

  public constructor(
    private readonly log: Logger,
    private readonly options: IPolledCommandOptions<T>
  ) {
    // The container's observable plugin does not activate objects a service creates itself.
    makeObservable(this);
  }

  /**
   * Latest reading, or null before the first and while nothing watches.
   */
  @Computed()
  public get value(): Nullable<T> {
    return this.reading;
  }

  /**
   * Adds a watcher; the first one starts the poll with an immediate read.
   *
   * @returns Removes this watcher; the poll stops with the last one. Repeated calls do nothing.
   */
  public watch(): () => void {
    let isWatching: boolean = true;

    this.watchers += 1;

    if (this.watchers === 1) {
      this.start();
    }

    return () => {
      if (!isWatching) {
        return;
      }

      isWatching = false;
      this.watchers -= 1;

      if (this.watchers === 0) {
        this.stop();
      }
    };
  }

  private start(): void {
    this.generation += 1;
    this.timer = setInterval(() => void this.poll(), this.options.interval);

    document.addEventListener("visibilitychange", this.onVisibilityChange);

    void this.poll();
  }

  private stop(): void {
    if (this.timer) {
      clearInterval(this.timer);
      this.timer = null;
    }

    document.removeEventListener("visibilitychange", this.onVisibilityChange);

    this.generation += 1;
    this.isReading = false;
    this.accept(null);
  }

  private async poll(): Promise<void> {
    if (this.isReading || document.visibilityState === "hidden") {
      return;
    }

    const generation: number = this.generation;

    this.isReading = true;

    try {
      const next: Nullable<T> = await this.options.read();

      if (generation === this.generation) {
        this.accept(next);
      }
    } catch (error: unknown) {
      this.log.warn("Unexpected error during polling:", error);
    } finally {
      if (generation === this.generation) {
        this.isReading = false;
      }
    }
  }

  @BoundAction()
  private accept(next: Nullable<T>): void {
    // An equal reading notifies no observer.
    if (!this.isSame(this.reading, next)) {
      this.reading = next;
    }
  }

  private isSame(previous: Nullable<T>, next: Nullable<T>): boolean {
    if (previous === null || next === null || !this.options.equals) {
      return Object.is(previous, next);
    }

    return this.options.equals(previous, next);
  }
}
