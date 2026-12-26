import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { emitMockChannelMessage, mockIpcCommands, resetMockChannels, resetMockInvoke } from "@xrf/ipc/testing";
import { ARCHIVES_JOB_PACK } from "@xrf/ipc/types/xrf-editor-archives";

import { mockJobDescription } from "@/core/jobs/fixtures/job.mocks";
import {
  JOBS_ATTACH_COMMAND,
  JOBS_LIST_COMMAND,
  JOBS_POLL_INTERVAL,
  JOBS_SLOW_LISTING,
  mockWatchedJobsService,
} from "@/core/jobs/fixtures/jobs-service";
import { EToolId } from "@/core/routing/tool";

describe("JobsService adoption", () => {
  beforeEach(() => {
    resetMockInvoke();
    resetMockChannels();
    jest.useFakeTimers();
  });

  afterEach(() => {
    jest.useRealTimers();
  });

  it("takes over a job the backend was already running", async () => {
    // After a reload the run continues in the backend, unknown to this window.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()] });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    expect(service.jobs).toHaveLength(1);
    expect(service.jobs[0].id).toBe("b8f0");
    expect(service.jobs[0].isAdopted).toBe(true);
  });

  it("watches an adopted job over a channel of its own", async () => {
    // The run still reports to the channel of the page that reloaded, until this window attaches its own.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()], [JOBS_ATTACH_COMMAND]: true });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    emitMockChannelMessage({
      scopes: [{ id: "write", completed: 4, total: 10, unit: "items" }],
      duration: 1200,
      detail: null,
    });

    expect(service.getJob("b8f0")?.progress?.scopes[0].completed).toBe(4);
  });

  it("keeps the listing from overwriting what the channel is reporting", async () => {
    // A listing lags the channel, so applying both would move the bar backwards.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()], [JOBS_ATTACH_COMMAND]: true });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    emitMockChannelMessage({
      scopes: [{ id: "write", completed: 9, total: 10, unit: "items" }],
      duration: 3000,
      detail: null,
    });

    mockIpcCommands({
      [JOBS_LIST_COMMAND]: [
        mockJobDescription({
          progress: {
            scopes: [{ id: "write", completed: 2, total: 10, unit: "items" }],
            duration: 1000,
            detail: null,
          },
        }),
      ],
      [JOBS_ATTACH_COMMAND]: true,
    });

    await jest.advanceTimersByTimeAsync(JOBS_POLL_INTERVAL);

    expect(service.getJob("b8f0")?.progress?.scopes[0].completed).toBe(9);
  });

  it("still follows a job by asking when it cannot be attached to", async () => {
    // The job can finish before the attach, or the command can fail.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()], [JOBS_ATTACH_COMMAND]: false });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    mockIpcCommands({
      [JOBS_LIST_COMMAND]: [
        mockJobDescription({
          progress: {
            scopes: [{ id: "write", completed: 7, total: 10, unit: "items" }],
            duration: 2000,
            detail: null,
          },
        }),
      ],
      [JOBS_ATTACH_COMMAND]: false,
    });

    await jest.advanceTimersByTimeAsync(JOBS_POLL_INTERVAL);

    expect(service.getJob("b8f0")?.progress?.scopes[0].completed).toBe(7);
  });

  it("drops an adoption the window that asked for it no longer wants", async () => {
    // The listing answers after deprovisioning, so it must adopt nothing and start no timer.
    mockIpcCommands({
      [JOBS_LIST_COMMAND]: () =>
        new Promise((resolve) => setTimeout(() => resolve([mockJobDescription()]), JOBS_SLOW_LISTING)),
      [JOBS_ATTACH_COMMAND]: true,
    });

    const { service } = mockWatchedJobsService();

    void service.onProvision(1);

    service.onDeprovision(1);

    await jest.advanceTimersByTimeAsync(JOBS_SLOW_LISTING);

    expect(service.jobs).toHaveLength(0);
    expect(jest.getTimerCount()).toBe(0);
  });

  it("lets the newest provision own the adoption when an older one is still asking", async () => {
    // A reload during start-up, or React strict mode, leaves two listings in flight.
    mockIpcCommands({
      [JOBS_LIST_COMMAND]: () =>
        new Promise((resolve) => setTimeout(() => resolve([mockJobDescription()]), JOBS_SLOW_LISTING)),
      [JOBS_ATTACH_COMMAND]: true,
    });

    const { service } = mockWatchedJobsService();

    void service.onProvision(1);
    void service.onProvision(2);

    await jest.advanceTimersByTimeAsync(JOBS_SLOW_LISTING);

    expect(service.jobs).toHaveLength(1);
    expect(service.getJob("b8f0")?.isAdopted).toBe(true);
  });

  it("adopts one job once when the same service is provisioned twice", async () => {
    // React strict mode provisions the same service twice in development.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()] });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);
    service.onDeprovision(1);
    await service.onProvision(2);

    expect(service.jobs).toHaveLength(1);
  });

  it("adopts nothing when the backend has already finished everything", async () => {
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription({ outcome: "completed" })] });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    expect(service.jobs).toHaveLength(0);
  });

  it("carries what an adopted job was asked to do", async () => {
    // The page that sent the arguments is gone, so the backend's copy is the only one.
    mockIpcCommands({
      [JOBS_LIST_COMMAND]: [mockJobDescription({ request: { source: "c:\\gamedata", destination: "c:\\out" } })],
      [JOBS_ATTACH_COMMAND]: true,
    });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    expect(service.getJob("b8f0")?.request).toEqual({ source: "c:\\gamedata", destination: "c:\\out" });
  });

  it("lets a tool re-attach to an adopted job by kind", async () => {
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()] });

    const { service } = mockWatchedJobsService();

    await service.onProvision(1);

    expect(service.getJobOfKind(ARCHIVES_JOB_PACK)?.id).toBe("b8f0");
  });

  it("attributes an adopted job to the tool that owns its kind", async () => {
    // The notification panel resolves the source through the tool catalog, which does not know job kinds.
    mockIpcCommands({ [JOBS_LIST_COMMAND]: [mockJobDescription()], [JOBS_ATTACH_COMMAND]: true });

    const { service, raised } = mockWatchedJobsService();

    await service.onProvision(1);

    mockIpcCommands({
      [JOBS_LIST_COMMAND]: [mockJobDescription({ outcome: "completed" })],
      [JOBS_ATTACH_COMMAND]: true,
    });

    await jest.advanceTimersByTimeAsync(JOBS_POLL_INTERVAL);

    expect(raised[0].source).toBe(EToolId.ARCHIVES_PACKER);
    expect(raised[0].details).toContain("Archive packing");
  });
});
