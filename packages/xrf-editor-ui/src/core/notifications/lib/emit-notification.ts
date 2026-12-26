import { EventBus } from "@wirestate/core";

import { EMIT_NOTIFICATION_EVENT, INotificationPayload } from "@/core/notifications/lib/notifications-types";

/**
 * Sends a notification to the notification centre over the event bus.
 */
export function emitNotification(bus: EventBus, payload: INotificationPayload): void {
  bus.emit<INotificationPayload>(EMIT_NOTIFICATION_EVENT, payload);
}
