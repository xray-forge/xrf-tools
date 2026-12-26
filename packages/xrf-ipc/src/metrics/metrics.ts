import { Nullable, Optional } from "@xrf/types";

import { IpcCallMeasurement } from "#/metrics/metrics.measurement";
import { isIpcProfilingEnabled } from "#/metrics/metrics.profiling";
import { IIpcCallSink, IIpcCommandMetrics, IIpcMetricsSnapshot } from "#/metrics/metrics.types";

/**
 * Prefix of a command's name on the wire, removed from the name it is counted under.
 */
const WIRE_PREFIX: string = "plugin:";

/**
 * Recorder of the frontend's backend calls since the window loaded or since the last reset.
 */
export class IpcMetricsRecorder implements IIpcCallSink {
  private readonly commands: Map<string, IIpcCommandMetrics> = new Map();

  private startedAt: number = performance.now();
  private inFlight: number = 0;
  private peakInFlight: number = 0;

  /**
   * Starts measuring one call.
   *
   * @param command - Fully qualified command name, such as `plugin:configs|read_document`, or a bulk route's name, such
   *   as `levels|read_sector`.
   * @returns Measurement to settle exactly once.
   */
  public measure(command: string): IpcCallMeasurement {
    return new IpcCallMeasurement(this, command);
  }

  public enterFlight(): void {
    this.inFlight += 1;

    if (this.inFlight > this.peakInFlight) {
      this.peakInFlight = this.inFlight;
    }
  }

  public recordAnswer(command: string, duration: number, received: Nullable<number>, sent: Nullable<number>): void {
    const entry: IIpcCommandMetrics = this.leaveFlightInto(command);

    entry.calls += 1;
    entry.duration += duration;

    if (duration > entry.slowest) {
      entry.slowest = duration;
    }

    // A response size is known for every byte command, but for a JSON one only when it is weighed.
    if (received !== null) {
      entry.received += received;
      entry.weighed += 1;
    }

    if (sent !== null) {
      entry.sent += sent;
    }
  }

  public recordFailure(command: string, duration: number): void {
    const entry: IIpcCommandMetrics = this.leaveFlightInto(command);

    entry.failures += 1;
    entry.failureDuration += duration;
  }

  /**
   * Returns the counts so far.
   *
   * Entries are copies, so later calls do not change them.
   *
   * @returns Every command with a settled call, and the totals over them.
   */
  public read(): IIpcMetricsSnapshot {
    const snapshot: IIpcMetricsSnapshot = {
      elapsed: performance.now() - this.startedAt,
      calls: 0,
      failures: 0,
      duration: 0,
      received: 0,
      sent: 0,
      weighed: 0,
      inFlight: this.inFlight,
      peakInFlight: this.peakInFlight,
      isProfiling: isIpcProfilingEnabled(),
      commands: [],
    };

    // Summed on each read, so the totals always match the entries.
    for (const entry of this.commands.values()) {
      snapshot.calls += entry.calls;
      snapshot.failures += entry.failures;
      snapshot.duration += entry.duration;
      snapshot.received += entry.received;
      snapshot.sent += entry.sent;
      snapshot.weighed += entry.weighed;
      snapshot.commands.push({ ...entry });
    }

    return snapshot;
  }

  /**
   * Clears the counts and restarts the clock.
   *
   * Peak concurrency restarts at the number of calls now in flight.
   */
  public reset(): void {
    this.commands.clear();

    this.startedAt = performance.now();
    this.peakInFlight = this.inFlight;
  }

  /**
   * Takes a settled call out of flight and returns the entry to count it in.
   *
   * @param command - Fully qualified command name of the call.
   */
  private leaveFlightInto(command: string): IIpcCommandMetrics {
    this.inFlight -= 1;

    const name: string = command.startsWith(WIRE_PREFIX) ? command.slice(WIRE_PREFIX.length) : command;
    const known: Optional<IIpcCommandMetrics> = this.commands.get(name);

    if (known) {
      return known;
    }

    const entry: IIpcCommandMetrics = {
      command: name,
      calls: 0,
      failures: 0,
      duration: 0,
      failureDuration: 0,
      slowest: 0,
      received: 0,
      sent: 0,
      weighed: 0,
    };

    this.commands.set(name, entry);

    return entry;
  }
}

/**
 * Recorder every backend call reports to.
 *
 * It is a constant rather than a bound service, since calls start before any container exists.
 */
export const IPC_METRICS: IpcMetricsRecorder = new IpcMetricsRecorder();
