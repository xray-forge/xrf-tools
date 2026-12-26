import { Nullable } from "@xrf/types";

import { ENotificationSeverity, INotification } from "@/core/notifications/lib";

/**
 * Severities whose rows colour their title and show the first line of `details` while collapsed.
 *
 * That line is usually the reason of the failure.
 */
const ATTENTION_SEVERITIES: ReadonlySet<ENotificationSeverity> = new Set([
  ENotificationSeverity.ERROR,
  ENotificationSeverity.WARNING,
]);

/**
 * Row of the panel: a record and the count of identical records in a run.
 */
export interface INotificationEntry {
  notification: INotification;
  /** Number of records in the run, at least 1. */
  repeatCount: number;
}

/**
 * Returns whether a severity is urgent, so its row is coloured and previews its details.
 *
 * @param severity - Severity of the record.
 */
export function isAttentionSeverity(severity: ENotificationSeverity): boolean {
  return ATTENTION_SEVERITIES.has(severity);
}

/**
 * Returns whether two records look the same in a row.
 */
function isSameEvent(one: INotification, other: INotification): boolean {
  return (
    one.severity === other.severity &&
    one.source === other.source &&
    one.title === other.title &&
    one.details === other.details
  );
}

/**
 * Groups stored records into the rows the panel draws, a run of identical ones becoming one counted row.
 *
 * @param notifications - Records, newest first.
 * @returns Rows, newest first.
 */
export function toNotificationEntries(notifications: Array<INotification>): Array<INotificationEntry> {
  const entries: Array<INotificationEntry> = [];

  for (const notification of notifications) {
    const previous: Nullable<INotificationEntry> = entries.at(-1) ?? null;

    if (previous && isSameEvent(previous.notification, notification)) {
      previous.repeatCount += 1;
      continue;
    }

    entries.push({ notification, repeatCount: 1 });
  }

  return entries;
}
