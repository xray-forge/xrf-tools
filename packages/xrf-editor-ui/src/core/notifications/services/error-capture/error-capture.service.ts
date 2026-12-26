import { EventBus, inject, Injectable, OnDeactivation, OnProvision, ProvisionId } from "@wirestate/core";
import { BoundAction } from "@wirestate/mobx";
import { transformError } from "@xrf/errors";
import { ELogLevel, Logger } from "@xrf/logging";

import { APPLICATION_SOURCE, emitNotification, ENotificationSeverity } from "@/core/notifications/lib";
import { ICapturedFailure } from "@/core/notifications/services/error-capture/error-capture.service.failure";

/**
 * Recorder of uncaught errors and unhandled rejections, as developer notifications and UI log errors.
 */
@Injectable()
export class ErrorCaptureService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Whether a failure is being recorded, so a failure in that code cannot loop. */
  private isRecording: boolean = false;

  /**
   * @param eventBus - Event bus that carries the notifications.
   */
  public constructor(private readonly eventBus: EventBus = inject(EventBus)) {}

  /**
   * Adds the global error and rejection listeners.
   */
  @OnProvision()
  public onProvision(provisionId: ProvisionId): void {
    this.log.info("Provisioning:", provisionId);

    window.addEventListener("error", this.onWindowError);
    window.addEventListener("unhandledrejection", this.onUnhandledRejection);
  }

  /**
   * Removes the global error and rejection listeners.
   */
  @OnDeactivation()
  public onDeactivation(): void {
    this.log.info("Deactivating");

    window.removeEventListener("error", this.onWindowError);
    window.removeEventListener("unhandledrejection", this.onUnhandledRejection);
  }

  /**
   * Records an uncaught window error that carries an error or a message.
   */
  @BoundAction()
  public onWindowError(event: ErrorEvent): void {
    // A failed resource load sends the same event with neither, and is not worth recording.
    if (!event.error && !event.message) {
      return;
    }

    const where: string = event.filename ? `${event.filename}:${event.lineno}:${event.colno}` : "unknown location";

    this.record({
      what: `Uncaught error at ${where}`,
      details: where,
      message: event.error ? transformError(event.error).message : event.message,
      cause: event.error instanceof Error ? event.error : null,
    });
  }

  /**
   * Records an unhandled promise rejection.
   */
  @BoundAction()
  public onUnhandledRejection(event: PromiseRejectionEvent): void {
    this.record({
      what: "Unhandled rejection",
      details: "unhandled rejection",
      message: transformError(event.reason).message,
      cause: event.reason instanceof Error ? event.reason : null,
    });
  }

  /**
   * Records a failure in the UI log and as a developer notification, unless one is already being recorded.
   */
  private record(failure: ICapturedFailure): void {
    if (this.isRecording) {
      return;
    }

    this.isRecording = true;

    try {
      // The browser has already printed the failure to the console, so it goes to the UI log alone.
      this.log.record(ELogLevel.ERROR, `${failure.what}:`, failure.cause ?? failure.message);

      emitNotification(this.eventBus, {
        details: failure.details,
        severity: ENotificationSeverity.DEV,
        source: APPLICATION_SOURCE,
        title: failure.message,
      });
    } finally {
      this.isRecording = false;
    }
  }
}
