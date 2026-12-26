import { Channel, isTauri } from "@tauri-apps/api/core";
import { EventBus, inject, Injectable } from "@wirestate/core";
import { transformError } from "@xrf/errors";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { assetsCommands } from "#/commands/assets";
import { SESSION_CHANGE_EVENT } from "#/session/session.types";
import { AssetChangeEvent, SessionChange } from "#/types/xrf-editor-core";

/**
 * Subscription of the window to committed changes.
 *
 * Each session of a change is emitted as its own `SESSION_CHANGE_EVENT`.
 */
@Injectable()
export class SessionChangesService {
  public readonly log: Logger = new Logger("session-changes.service");

  /** Pending or active subscription, or null before the first request and after a failed one. */
  private subscription: Nullable<Promise<void>> = null;

  public constructor(private readonly eventBus: EventBus = inject(EventBus)) {}

  /**
   * Subscribes the window once; later calls return the same subscription.
   *
   * A failure is logged, and the next call tries again. Outside the desktop shell it does nothing.
   *
   * @returns Resolves once the backend accepts or refuses the subscription.
   */
  public listen(): Promise<void> {
    if (!isTauri()) {
      return Promise.resolve();
    }

    this.subscription ??= this.subscribe();

    return this.subscription;
  }

  private async subscribe(): Promise<void> {
    const changes: Channel<AssetChangeEvent> = new Channel<AssetChangeEvent>();

    changes.onmessage = (event: AssetChangeEvent): void => this.route(event);

    try {
      await assetsCommands.subscribeChanges(changes);
    } catch (error: unknown) {
      this.subscription = null;
      this.log.error("Could not subscribe to committed changes:", transformError(error));
    }
  }

  private route(event: AssetChangeEvent): void {
    this.log.info("Change committed:", event.revision, "sessions:", event.sessions.length);

    for (const change of event.sessions) {
      this.eventBus.emit<SessionChange>(SESSION_CHANGE_EVENT, change);
    }
  }
}
