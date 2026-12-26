import { Nullable } from "@xrf/types";

import { isIpcProfilingEnabled } from "#/metrics/metrics.profiling";
import { IIpcCallSink } from "#/metrics/metrics.types";

/** Measurement of one backend call, settled once with its outcome. */
export class IpcCallMeasurement {
  /** Whether the call weighs its payloads, fixed when it starts. */
  public readonly isWeighing: boolean = isIpcProfilingEnabled();

  private readonly sink: IIpcCallSink;
  private readonly command: string;
  private readonly startedAt: number = performance.now();

  /**
   * @param sink - Recorder that receives the call's outcome.
   * @param command - Fully qualified command name, such as `plugin:configs|read_document`, or a bulk route's name, such
   *   as `levels|read_sector`.
   */
  public constructor(sink: IIpcCallSink, command: string) {
    this.sink = sink;
    this.command = command;

    sink.enterFlight();
  }

  /**
   * Records a resolved call.
   *
   * @param received - Response bytes, or null when the response was not weighed.
   * @param sent - Request bytes, or null when the request was not weighed.
   */
  public recordAnswer(received: Nullable<number>, sent: Nullable<number>): void {
    this.sink.recordAnswer(this.command, this.elapsed(), received, sent);
  }

  /**
   * Records a rejected call, counted apart from the resolved ones.
   */
  public recordFailure(): void {
    this.sink.recordFailure(this.command, this.elapsed());
  }

  /**
   * Returns the time since the call started, in milliseconds.
   */
  private elapsed(): number {
    return performance.now() - this.startedAt;
  }
}
