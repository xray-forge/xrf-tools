import { CommandBus, EventBus, inject, Injectable, QueryBus } from "@wirestate/core";
import { transformError } from "@xrf/errors";
import { isCancellation } from "@xrf/flow";
import { Logger } from "@xrf/logging";

import { IKeybindCommand, toKeybindCommandEnabledQuery } from "@/core/commands/lib/command-descriptor";
import { APPLICATION_SOURCE, emitNotification, ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Runs declared keybind commands and reports whether they are available.
 */
@Injectable()
export class KeybindCommandsService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  public constructor(
    private readonly commandBus: CommandBus = inject(CommandBus),
    private readonly queryBus: QueryBus = inject(QueryBus),
    private readonly eventBus: EventBus = inject(EventBus)
  ) {}

  /**
   * Returns whether a handler is registered for the command.
   */
  public isImplemented(descriptor: IKeybindCommand): boolean {
    return this.commandBus.hasHandler(descriptor.id);
  }

  /**
   * Returns whether a handler is registered and its guard allows the command now.
   */
  public isAvailable(descriptor: IKeybindCommand): boolean {
    if (!this.isImplemented(descriptor)) {
      return false;
    }

    return (
      this.queryBus.query<boolean>(toKeybindCommandEnabledQuery(descriptor), undefined, { optional: true }) ?? true
    );
  }

  /**
   * Runs a command when it is available; a failure raises a notification instead of throwing.
   *
   * @returns Whether the command was dispatched.
   */
  public execute(descriptor: IKeybindCommand): boolean {
    if (!this.isAvailable(descriptor)) {
      return false;
    }

    this.log.info("Executing command:", descriptor.id);

    this.commandBus.executeAsync(descriptor.id, undefined, { optional: true }).catch((error: unknown) => {
      // A superseded flow rejects on purpose, so its cancellation is not a failure.
      if (isCancellation(error)) {
        return;
      }

      this.log.error("Command failed:", descriptor.id, error);

      emitNotification(this.eventBus, {
        details: transformError(error).message,
        severity: ENotificationSeverity.ERROR,
        source: APPLICATION_SOURCE,
        title: `Could not ${descriptor.label.toLowerCase()}`,
      });
    });

    return true;
  }
}
