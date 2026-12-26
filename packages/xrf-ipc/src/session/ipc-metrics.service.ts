import { Injectable, OnDeprovision, OnProvision, ProvisionId } from "@wirestate/core";
import { BoundAction, Observable } from "@wirestate/mobx";
import { Logger } from "@xrf/logging";

import { IIpcMetricsSnapshot, IPC_METRICS, isIpcProfilingEnabled, setIpcProfilingEnabled } from "#/metrics/index";

/**
 * Service that exposes the IPC metrics to views.
 */
@Injectable()
export class IpcMetricsService {
  public readonly log: Logger = new Logger("ipc-metrics.service");

  /** Whether payloads are weighed, mirrored so views can observe it. */
  @Observable()
  public isProfilingEnabled: boolean = isIpcProfilingEnabled();

  @OnProvision()
  public onProvision(provisionId: ProvisionId): void {
    this.log.info("Provisioning:", provisionId);
  }

  @OnDeprovision()
  public onDeprovision(provisionId: ProvisionId): void {
    this.log.info("Deprovisioning:", provisionId);
  }

  /**
   * Turns payload weighing on or off for later calls.
   *
   * The application saves the choice through `subscribeToIpcProfiling`.
   */
  @BoundAction()
  public setProfilingEnabled(isEnabled: boolean): void {
    this.log.info("Set IPC profiling:", isEnabled);

    this.isProfilingEnabled = isEnabled;

    setIpcProfilingEnabled(isEnabled);
  }

  /**
   * Clears the counts and restarts the clock, without changing payload weighing.
   */
  @BoundAction()
  public reset(): void {
    this.log.info("Reset IPC metrics");

    IPC_METRICS.reset();
  }

  /**
   * Returns the counts since the window loaded or since the last reset.
   */
  public read(): IIpcMetricsSnapshot {
    return IPC_METRICS.read();
  }
}
