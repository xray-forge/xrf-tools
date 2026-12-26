import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { EventBus, WireEvent } from "@wirestate/core";
import { EJobsCommand } from "@xrf/ipc/commands/jobs";
import {
  emitMockChannelMessage,
  getMockChannels,
  mockIpcCommands,
  resetMockChannels,
  resetMockInvoke,
} from "@xrf/ipc/testing";
import { ARCHIVES_JOB_PACK, ARCHIVES_JOB_UNPACK } from "@xrf/ipc/types/xrf-editor-archives";
import { JobProgress } from "@xrf/ipc/types/xrf-job";
import { Nullable } from "@xrf/types";

import { IJobNotice, IJobOutcome, IJobSettledPayload, IJobState, JOB_SETTLED_EVENT } from "@/core/jobs/lib";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity, INotificationPayload } from "@/core/notifications/lib";
import { mockInjectedService } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";

import { JobsService } from "./jobs.service";

const CANCEL_COMMAND: string = EJobsCommand.CANCEL;

function progress(completed: number, total: Nullable<number> = 10): JobProgress {
  return {
    scopes: [{ id: "write", completed, total, unit: "items" }],
    duration: 1000,
    detail: null,
  };
}

function pending(): { descriptor: Parameters<JobsService["run"]>[0]; settle: (value: unknown) => void } {
  const command = deferred<unknown>();

  return {
    descriptor: {
      kind: ARCHIVES_JOB_PACK,
      invoke: () => command.promise,
      describe: (): IJobNotice => ({
        severity: ENotificationSeverity.SUCCESS,
        title: "Packed",
      }),
    } as Parameters<JobsService["run"]>[0],
    settle: command.resolve,
  };
}

describe("JobsService", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
  });

  it("lists a job before its command can answer", async () => {
    // A view rendering from `jobs` must see the job as soon as `run` returns.
    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    expect(service.jobs).toHaveLength(1);
    expect(service.jobs[0].id).toBe(run.id);
    expect(service.jobs[0].kind).toBe("archives.pack");
    expect(service.jobs[0].progress).toBeNull();

    settle(null);
    await run.promise;
  });

  it("mints a fresh identity for every run", async () => {
    // A reused id would let a late cancel reach the next run.
    const { service } = mockInjectedService(JobsService);
    const first = pending();
    const second = pending();

    const one = service.run(first.descriptor);
    const two = service.run(second.descriptor);

    expect(one.id).not.toBe(two.id);

    first.settle(null);
    second.settle(null);
    await Promise.all([one.promise, two.promise]);
  });

  it("routes a snapshot to the job whose channel carried it", async () => {
    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    emitMockChannelMessage(progress(4));

    expect(service.getJob(run.id)?.progress?.scopes[0].completed).toBe(4);

    settle(null);
    await run.promise;
  });

  it("keeps each run's snapshots to its own job", async () => {
    const { service } = mockInjectedService(JobsService);
    const first = pending();
    const second = pending();

    const one = service.run(first.descriptor);
    const two = service.run(second.descriptor);

    getMockChannels()[0].onmessage(progress(1));
    getMockChannels()[1].onmessage(progress(7));

    expect(service.getJob(one.id)?.progress?.scopes[0].completed).toBe(1);
    expect(service.getJob(two.id)?.progress?.scopes[0].completed).toBe(7);

    first.settle(null);
    second.settle(null);
    await Promise.all([one.promise, two.promise]);
  });

  it("marks a job as asked to stop and tells the backend", async () => {
    // The job stays listed until it stops, at a boundary it chooses.
    mockIpcCommands({ [CANCEL_COMMAND]: true });

    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    service.cancel(run.id);

    expect(service.getJob(run.id)?.isCancelRequested).toBe(true);

    settle(null);
    await run.promise;
  });

  it("forgets a job once it settles", async () => {
    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    settle(null);
    await run.promise;

    expect(service.jobs).toHaveLength(0);
    expect(service.getJob(run.id)).toBeNull();
  });

  it("forgets a job that failed and hands the failure on", async () => {
    const { service } = mockInjectedService(JobsService);

    const run = service.run({
      kind: ARCHIVES_JOB_PACK,
      invoke: () => Promise.reject(new Error("volume cap refuses particles.xr")),
      describe: (): IJobNotice => ({
        severity: ENotificationSeverity.ERROR,
        title: "Failed",
      }),
    });

    await expect(run.promise).rejects.toThrow("volume cap refuses particles.xr");
    expect(service.jobs).toHaveLength(0);
  });

  it("finds a running job by kind, which is how a rebuilt view re-attaches", async () => {
    // The tool's service dies with its container, so only the kind can find the run again.
    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    expect(service.getJobOfKind(ARCHIVES_JOB_PACK)?.id).toBe(run.id);
    expect(service.getJobOfKind(ARCHIVES_JOB_UNPACK)).toBeNull();

    settle(null);
    await run.promise;

    expect(service.getJobOfKind(ARCHIVES_JOB_PACK)).toBeNull();
  });

  it("notifies exactly once, when the job ends and not while it runs", async () => {
    const { service, container } = mockInjectedService(JobsService);
    const raised: Array<INotificationPayload> = [];

    container
      .get(EventBus)
      .subscribe(EMIT_NOTIFICATION_EVENT, (event: WireEvent<INotificationPayload>) =>
        raised.push(event.payload as INotificationPayload)
      );

    const { descriptor, settle } = pending();
    const run = service.run(descriptor);

    emitMockChannelMessage(progress(1));
    emitMockChannelMessage(progress(2));

    expect(raised).toHaveLength(0);

    settle(null);
    await run.promise;

    expect(raised).toHaveLength(1);
    expect(raised[0].title).toBe("Packed");
  });

  it("delivers opaque results without inventing a outcome from a cancellation request", async () => {
    const { service, container } = mockInjectedService(JobsService);
    const settled: Array<IJobSettledPayload | undefined> = [];
    const { descriptor, settle } = pending();
    const run = service.run(descriptor);
    const result = { count: 3 };

    container.get(EventBus).subscribe(JOB_SETTLED_EVENT, (event: WireEvent<IJobSettledPayload>) => {
      expect(service.getJob(run.id)).toBeNull();
      settled.push(event.payload);
    });

    service.cancel(run.id);
    settle(result);

    await expect(run.promise).resolves.toBe(result);

    expect(settled).toEqual([{ id: run.id, kind: descriptor.kind, outcome: null, error: null, result }]);
  });

  it("tells the tool whether stopping was asked for when it describes the outcome", async () => {
    mockIpcCommands({ [CANCEL_COMMAND]: true });

    const { service } = mockInjectedService(JobsService);
    const describe = jest.fn((outcome: IJobOutcome<unknown>): INotificationPayload => {
      expect(outcome.isCancelRequested).toBe(true);

      return { severity: ENotificationSeverity.INFO, source: "archives-packer", title: "Stopped" };
    });

    const command = deferred<unknown>();
    const run = service.run({
      kind: ARCHIVES_JOB_PACK,
      invoke: () => command.promise,
      describe,
    });

    service.cancel(run.id);
    command.resolve(null);

    await run.promise;

    expect(describe).toHaveBeenCalledTimes(1);
  });

  it("drops a snapshot that arrives after its job settled", async () => {
    // The transport is asynchronous, so a snapshot can arrive after the run settled.
    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);
    const channel = getMockChannels()[0];

    settle(null);
    await run.promise;

    channel.onmessage(progress(9));

    expect(service.jobs).toHaveLength(0);
  });

  it("keeps working when a cancel is refused because the job already finished", async () => {
    mockIpcCommands({
      [CANCEL_COMMAND]: () => {
        throw new Error("no such job");
      },
    });

    const { service } = mockInjectedService(JobsService);
    const { descriptor, settle } = pending();

    const run = service.run(descriptor);

    expect(() => service.cancel(run.id)).not.toThrow();

    const job: Nullable<IJobState> = service.getJob(run.id);

    expect(job?.isCancelRequested).toBe(true);

    settle(null);
    await run.promise;
  });
});
