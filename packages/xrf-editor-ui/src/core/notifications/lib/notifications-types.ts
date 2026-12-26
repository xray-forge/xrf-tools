import { EventType } from "@wirestate/core";

/**
 * Event that adds a notification to the notification centre.
 */
export const EMIT_NOTIFICATION_EVENT: EventType = Symbol("@/notification/emit");

/**
 * Notification urgency, ranked by `NOTIFICATION_SEVERITY_RANK` rather than declaration order.
 */
export enum ENotificationSeverity {
  /** Diagnostic trace for tool developers. */
  DEV = "dev",
  /** Successful outcome. */
  SUCCESS = "success",
  /** Informational outcome. */
  INFO = "info",
  /** Outcome that may require attention. */
  WARNING = "warning",
  /** Failed outcome. */
  ERROR = "error",
}

/**
 * Rank of each severity; the unread badge takes the colour of the highest one waiting.
 */
export const NOTIFICATION_SEVERITY_RANK: Record<ENotificationSeverity, number> = {
  [ENotificationSeverity.DEV]: -1,
  [ENotificationSeverity.SUCCESS]: 0,
  [ENotificationSeverity.INFO]: 1,
  [ENotificationSeverity.WARNING]: 2,
  [ENotificationSeverity.ERROR]: 3,
};

/**
 * Source of notifications that belong to no tool.
 */
export const APPLICATION_SOURCE: string = "application";

/**
 * Notification as its emitter supplies it; the service adds the remaining fields.
 */
export interface INotificationPayload {
  /** Urgency of the recorded outcome. */
  severity: ENotificationSeverity;
  /** Tool that produced the outcome. */
  source: string;
  /** Short outcome summary shown in the collapsed row. */
  title: string;
  /** Longer context, such as a path or an error message, shown when the row is expanded. */
  details?: string;
}

/**
 * Notification stored by the notification service.
 */
export interface INotification extends INotificationPayload {
  /** Monotonically increasing record identifier. */
  id: string;
  /** Creation time as milliseconds since the Unix epoch. */
  createdAt: number;
  /** Whether the notification has been acknowledged in the panel. */
  isRead: boolean;
}
