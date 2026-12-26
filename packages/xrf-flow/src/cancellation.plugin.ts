import { WirestatePlugin } from "@wirestate/core";

import { cancelFlows } from "#/lanes";

/**
 * Cancels a service's flows when its container releases it.
 */
export class FlowCancellationPlugin implements WirestatePlugin {
  /**
   * Cancels pending flows after the service's own deactivation hook.
   *
   * Deprovision leaves them running, because React can reprovision the same instance.
   *
   * @param instance - Service being released by its container.
   */
  public onDeactivate(instance: object): void {
    cancelFlows(instance);
  }
}
