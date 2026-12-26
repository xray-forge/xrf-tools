import { Injectable, OnDeprovision, OnEvent, OnProvision, ProvisionId, WireEvent } from "@wirestate/core";
import { BoundAction, Computed, Observable } from "@wirestate/mobx";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import {
  EMIT_NOTIFICATION_EVENT,
  ENotificationSeverity,
  INotification,
  INotificationPayload,
  NOTIFICATION_SEVERITY_RANK,
} from "@/core/notifications/lib";

/**
 * Store of the application's notifications.
 */
@Injectable()
export class NotificationsService {
  /** Number of user-facing notifications kept. */
  public static readonly LIMIT: number = 200;

  /** Number of developer traces kept, counted separately. */
  public static readonly DEV_LIMIT: number = 100;

  public readonly log: Logger = new Logger(__MODULE_NAME__);

  /** Id of the latest record; ids increase in order of creation. */
  private nextId: number = 0;

  /** User-facing notifications, newest first. */
  @Observable()
  public notifications: Array<INotification> = [];

  /** Developer traces, newest first, recorded even when dev mode is off. */
  @Observable()
  public devNotifications: Array<INotification> = [];

  /**
   * User-facing notifications and developer traces together, newest first.
   *
   * Computed, so observers get the same array until a list changes.
   */
  @Computed()
  public get allNotifications(): Array<INotification> {
    // Ids order records created in the same millisecond.
    return [...this.notifications, ...this.devNotifications].sort(
      (first: INotification, second: INotification) => Number(second.id) - Number(first.id)
    );
  }

  /**
   * Number of unread user-facing notifications.
   */
  @Computed()
  public get unreadCount(): number {
    return this.notifications.reduce((count: number, it: INotification) => (it.isRead ? count : count + 1), 0);
  }

  /**
   * Highest severity among unread user-facing notifications, or null when all are read.
   */
  @Computed()
  public get highestUnreadSeverity(): Nullable<ENotificationSeverity> {
    let highest: Nullable<ENotificationSeverity> = null;

    for (const notification of this.notifications) {
      if (
        !notification.isRead &&
        (highest === null || NOTIFICATION_SEVERITY_RANK[notification.severity] > NOTIFICATION_SEVERITY_RANK[highest])
      ) {
        highest = notification.severity;
      }
    }

    return highest;
  }

  @OnProvision()
  public async onProvision(provisionId: ProvisionId): Promise<void> {
    this.log.info("Provisioning:", provisionId);
  }

  @OnDeprovision()
  public onDeprovision(provisionId: ProvisionId): void {
    this.log.info("Deprovisioning:", provisionId);
  }

  /**
   * Stores a notification with its id and creation time.
   */
  @BoundAction()
  public push(payload: INotificationPayload): void {
    const notification: INotification = {
      ...payload,
      id: String((this.nextId += 1)),
      createdAt: Date.now(),
      isRead: false,
    };

    if (payload.severity === ENotificationSeverity.DEV) {
      this.devNotifications = [notification, ...this.devNotifications].slice(0, NotificationsService.DEV_LIMIT);

      return;
    }

    this.log.info("Notification pushed:", payload.title, notification);

    this.notifications = [notification, ...this.notifications].slice(0, NotificationsService.LIMIT);
  }

  /**
   * Marks every user-facing notification as read.
   *
   * The open panel also calls it for records that arrive meanwhile, or the badge would count records already on screen.
   */
  @BoundAction()
  public markAllRead(): void {
    if (this.unreadCount) {
      this.log.info("Marking all notifications as read");
      this.notifications = this.notifications.map((it: INotification) => (it.isRead ? it : { ...it, isRead: true }));
    }
  }

  /**
   * Removes all user-facing notifications and developer traces.
   */
  @BoundAction()
  public clear(): void {
    this.log.info("Clear all notifications");
    this.notifications = [];
    this.devNotifications = [];
  }

  /**
   * Stores a notification received over the event bus.
   */
  @OnEvent(EMIT_NOTIFICATION_EVENT)
  public onNotificationPush(event: WireEvent<INotificationPayload>): void {
    if (!event.payload) {
      return this.log.warn("Ignoring notification event with no payload");
    }

    this.push(event.payload);
  }
}
