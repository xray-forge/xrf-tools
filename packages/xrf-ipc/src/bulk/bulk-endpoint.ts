import { Nullable } from "@xrf/types";

import { transportCommands } from "#/commands/transport";
import { TransportEndpoint } from "#/types/xrf-editor-core";

/**
 * Address and token of the loopback transport, requested from the backend once per page load.
 *
 * The backend keeps both from its launch until it exits.
 */
export class BulkEndpoint {
  private readonly ask: () => Promise<TransportEndpoint>;
  private endpoint: Nullable<Promise<TransportEndpoint>> = null;

  /**
   * @param ask - Function that requests the endpoint from the backend.
   */
  public constructor(ask: () => Promise<TransportEndpoint>) {
    this.ask = ask;
  }

  /**
   * Returns the endpoint, requesting it on the first call.
   *
   * A failed request is forgotten, so the next call tries again.
   */
  public get(): Promise<TransportEndpoint> {
    if (this.endpoint) {
      return this.endpoint;
    }

    const asked: Promise<TransportEndpoint> = this.ask();

    this.endpoint = asked;
    asked.catch((): void => {
      if (this.endpoint === asked) {
        this.endpoint = null;
      }
    });

    return asked;
  }
}

/**
 * Endpoint every bulk call uses.
 */
export const BULK_ENDPOINT: BulkEndpoint = new BulkEndpoint(() => transportCommands.getEndpoint());
