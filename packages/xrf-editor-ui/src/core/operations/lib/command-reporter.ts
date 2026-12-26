import { EventBus, inject } from "@wirestate/core";
import { transformError } from "@xrf/errors";
import { call, TFlow } from "@xrf/flow";
import { formatDuration } from "@xrf/format";
import { SESSION_TOOL } from "@xrf/ipc/session";
import { Logger, Timer } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { emitNotification, ENotificationSeverity } from "@/core/notifications/lib";

/**
 * Outcome of a finished command: its result or its error.
 */
export type TCommandCompletion<T> = { result: T; error: null } | { result: null; error: Error };

/**
 * Notification about a finished command; the reporter adds its source.
 */
export interface ICommandNotice {
  title: string;
  details?: string;
  /** Severity, by default a success; a warning suits a command that succeeded with a caveat. */
  severity?: ENotificationSeverity;
}

/**
 * Native command with its log name and notifications.
 */
export interface ICommandReport<T> {
  /** Name of the command in log lines, such as `Export externs manifest`. */
  name: string;
  /** Path or root the command works on, added to log lines and failure details; null when nothing names it. */
  subject?: Nullable<string>;
  /** Starts the command. */
  command: () => Promise<T>;
  /** Title of the failure notification. */
  failure: string;
  /** Severity of a failure, by default an error; lower it for a command the user did not start. */
  failureSeverity?: ENotificationSeverity;
  /** Returns the notification of a success, or null for none; absent when a success is never announced. */
  success?: (result: T) => Nullable<ICommandNotice>;
}

/**
 * Runner of native commands inside a service's flow, with uniform log lines and notifications.
 *
 * It logs the start, then the result or the failure with the time taken. A failed command never throws: the completion
 * carries the error. A flow cancelled during the command reports nothing more.
 */
export class CommandReporter {
  /**
   * @param log - Logger of the owning service.
   * @param eventBus - Event bus that carries the notifications.
   * @param source - Source of the notifications, by default the container's tool id.
   */
  public constructor(
    private readonly log: Logger,
    private readonly eventBus: EventBus = inject(EventBus),
    private readonly source: string = inject(SESSION_TOOL)
  ) {}

  /**
   * Runs a command inside the caller's flow and reports how it ended.
   */
  public *run<T>(report: ICommandReport<T>): TFlow<TCommandCompletion<T>> {
    const { name, subject = null, command, failure, failureSeverity = ENotificationSeverity.ERROR, success } = report;
    const subjects: Array<string> = subject === null ? [] : [subject];
    const timer: Timer = new Timer();

    this.log.info(`${name}:`, ...subjects);

    try {
      const result: T = yield* call(command());

      this.log.info(`${name} done:`, ...subjects, "in", formatDuration(timer.elapsed()));

      const notice: Nullable<ICommandNotice> = success?.(result) ?? null;

      if (notice) {
        this.notify(notice.severity ?? ENotificationSeverity.SUCCESS, notice);
      }

      return { result, error: null };
    } catch (caught: unknown) {
      const error: Error = transformError(caught);

      this.log.error(`${name} failed:`, ...subjects, "after", formatDuration(timer.elapsed()), error);
      this.notify(failureSeverity, {
        details: subject === null ? error.message : `${subject}\n${error.message}`,
        title: failure,
      });

      return { result: null, error };
    }
  }

  /**
   * Sends a notification about something other than a command's outcome, from the same source.
   */
  public notify(severity: ENotificationSeverity, notice: ICommandNotice): void {
    emitNotification(this.eventBus, { ...notice, severity, source: this.source });
  }
}
