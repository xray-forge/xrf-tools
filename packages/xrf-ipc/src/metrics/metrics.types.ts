import { Nullable } from "@xrf/types";

/** Counts of one command's calls. */
export interface IIpcCommandMetrics {
  /** Command name without the `plugin:` prefix. */
  command: string;
  /** Calls that resolved. */
  calls: number;
  /** Calls that rejected. */
  failures: number;
  /** Milliseconds spent in resolved calls; concurrent calls overlap, so it can exceed the elapsed time. */
  duration: number;
  /** Milliseconds spent in rejected calls. */
  failureDuration: number;
  /** Longest resolved call, in milliseconds. */
  slowest: number;
  /** Response bytes: always known for byte commands, for JSON ones only while profiling was on. */
  received: number;
  /** Request bytes, known only for calls made while profiling was on. */
  sent: number;
  /** Resolved calls whose response size is known and counted in `received`. */
  weighed: number;
}

/** Copy of the recorder's counts, with totals over every command. */
export interface IIpcMetricsSnapshot {
  /** Milliseconds since the window loaded or since the last reset. */
  elapsed: number;
  /** Resolved calls across every command. */
  calls: number;
  /** Rejected calls across every command. */
  failures: number;
  /** Milliseconds spent in resolved calls across every command. */
  duration: number;
  /** Response bytes measured across every command. */
  received: number;
  /** Request bytes measured across every command. */
  sent: number;
  /** Resolved calls whose response size is known. */
  weighed: number;
  /** Calls started and not yet settled. */
  inFlight: number;
  /** Most calls in flight at once; above one, `duration` can exceed `elapsed`. */
  peakInFlight: number;
  /** Whether payloads are weighed now. */
  isProfiling: boolean;
  /** One entry per command with a settled call, in no particular order. */
  commands: Array<IIpcCommandMetrics>;
}

/**
 * Receiver of a call's start and outcome, implemented by the recorder.
 *
 * Measurements depend on it rather than on the recorder, which avoids an import cycle.
 */
export interface IIpcCallSink {
  /**
   * Counts a call as in flight and raises the peak when needed.
   */
  enterFlight(): void;
  /**
   * Records a resolved call.
   *
   * @param command - Command name as sent on the wire.
   * @param duration - Time in flight, in milliseconds.
   * @param received - Response bytes, or null when the response was not weighed.
   * @param sent - Request bytes, or null when the request was not weighed.
   */
  recordAnswer(command: string, duration: number, received: Nullable<number>, sent: Nullable<number>): void;
  /**
   * Records a rejected call.
   *
   * @param command - Command name as sent on the wire.
   * @param duration - Time in flight, in milliseconds.
   */
  recordFailure(command: string, duration: number): void;
}
