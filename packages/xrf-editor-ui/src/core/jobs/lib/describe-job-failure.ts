import { ENotificationSeverity } from "@/core/notifications/lib";

import { IJobNotice } from "./jobs-types";

/**
 * Describes a failed job for the notification centre.
 *
 * @param title - Headline saying what could not be done.
 * @param subject - Path or reference the job worked on.
 * @param error - Failure reason.
 * @returns Error notice with the subject, then the reason.
 */
export function describeJobFailure(title: string, subject: string, error: Error): IJobNotice {
  return {
    details: [subject, error.message].join("\n"),
    severity: ENotificationSeverity.ERROR,
    title,
  };
}
