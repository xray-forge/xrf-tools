import { EventBus, WireEvent } from "@wirestate/core";
import { EJobsCommand } from "@xrf/ipc/commands/jobs";

import { IJobSettledPayload, JOB_SETTLED_EVENT } from "@/core/jobs/lib";
import { JobsService } from "@/core/jobs/services/jobs.service";
import { EMIT_NOTIFICATION_EVENT, INotificationPayload } from "@/core/notifications/lib";
import { IInjectedServiceMockDescriptor, mockInjectedService } from "@/fixtures/utils/container";

/**
 * Backend commands that list jobs and attach to one.
 */
export const JOBS_LIST_COMMAND: string = EJobsCommand.LIST;
export const JOBS_ATTACH_COMMAND: string = EJobsCommand.ATTACH;

/**
 * Interval between listing polls, in milliseconds.
 */
export const JOBS_POLL_INTERVAL: number = 1000;

/**
 * Delay of a slow listing, in milliseconds, so a test can provision again before it answers.
 */
export const JOBS_SLOW_LISTING: number = 50;

/**
 * Creates a jobs service and records what it announces.
 *
 * @returns The service, with the notifications and settled jobs raised so far.
 */
export function mockWatchedJobsService(): {
  service: JobsService;
  raised: Array<INotificationPayload>;
  settled: Array<IJobSettledPayload>;
} {
  const { service, container }: IInjectedServiceMockDescriptor<JobsService> = mockInjectedService(JobsService);
  const raised: Array<INotificationPayload> = [];
  const settled: Array<IJobSettledPayload> = [];

  container
    .get(EventBus)
    .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
      raised.push(event.payload as INotificationPayload)
    );

  container
    .get(EventBus)
    .subscribe(JOB_SETTLED_EVENT, (event: WireEvent<IJobSettledPayload>) =>
      settled.push(event.payload as IJobSettledPayload)
    );

  return { service, raised, settled };
}
