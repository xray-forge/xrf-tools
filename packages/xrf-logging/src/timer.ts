/**
 * Timer of an operation and its phases, for log lines.
 */
export class Timer {
  private readonly startedAt: number = performance.now();
  private lastAt: number = this.startedAt;

  /**
   * Returns the total time, which laps do not reset.
   *
   * @returns Whole milliseconds since construction.
   */
  public elapsed(): number {
    return Math.round(performance.now() - this.startedAt);
  }

  /**
   * Ends the current phase and starts the next one.
   *
   * @returns Whole milliseconds since the previous lap, or since construction for the first.
   */
  public lap(): number {
    const now: number = performance.now();
    const lap: number = Math.round(now - this.lastAt);

    this.lastAt = now;

    return lap;
  }
}
