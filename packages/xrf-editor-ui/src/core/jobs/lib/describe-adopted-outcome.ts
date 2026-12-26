import { JobOutcome } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { ENotificationSeverity } from "@/core/notifications/lib";

import { findJobKind, IJobKindDescriptor } from "./job-kinds";
import { IJobNotice, IJobState } from "./jobs-types";

const ADOPTED_SEVERITIES: Record<JobOutcome, ENotificationSeverity> = {
  completed: ENotificationSeverity.SUCCESS,
  cancelled: ENotificationSeverity.INFO,
  failed: ENotificationSeverity.ERROR,
};

const ADOPTED_TITLES: Record<JobOutcome, string> = {
  completed: "Finished while the window was reloading",
  cancelled: "Stopped while the window was reloading",
  failed: "Failed while the window was reloading",
};

/**
 * Describes how a job adopted after a reload ended, for the notification centre.
 *
 * @param job - The adopted job, as last seen.
 * @param outcome - Its outcome, or null when it left the backend's listing first.
 * @param error - Failure reason, when the backend recorded one.
 * @returns Notice naming the work by its label, or by its kind when this build does not know it.
 */
export function describeAdoptedOutcome(
  job: IJobState,
  outcome: Nullable<JobOutcome>,
  error: Nullable<string>
): IJobNotice {
  const described: Nullable<IJobKindDescriptor> = findJobKind(job.kind);
  const subject: string = described?.label ?? job.kind;

  if (!outcome) {
    // The job left the retained listing before this window looked again, so its outcome is unknown.
    return {
      details: [subject, "Its outcome is no longer recorded."].join("\n"),
      severity: ENotificationSeverity.INFO,
      title: "Ended while the window was reloading",
    };
  }

  return {
    details: [subject, ...(error ? [error] : [])].join("\n"),
    severity: ADOPTED_SEVERITIES[outcome],
    title: ADOPTED_TITLES[outcome],
  };
}
