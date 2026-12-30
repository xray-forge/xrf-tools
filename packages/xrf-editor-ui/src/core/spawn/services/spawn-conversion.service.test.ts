import { beforeEach, describe, expect, it } from "@jest/globals";
import { Container, EventBus } from "@wirestate/core";
import { EJobsCommand } from "@xrf/ipc/commands/jobs";
import { EXraySpawnCommand } from "@xrf/ipc/commands/xray-spawn";
import { SessionScopeService } from "@xrf/ipc/session";
import { listMockInvokeCalls, mockInvoke, mockIpcCommands } from "@xrf/ipc/testing";
import {
  SpawnConversionResult,
  SpawnConvertRequest,
  XRAY_SPAWN_JOB_UNPACK,
} from "@xrf/ipc/types/xrf-editor-xray-spawn";

import { IJobSettledPayload, JOB_SETTLED_EVENT } from "@/core/jobs/lib";
import { JobsService } from "@/core/jobs/services/jobs.service";
import { EMIT_NOTIFICATION_EVENT, ENotificationSeverity } from "@/core/notifications/lib";
import { SpawnConversionService } from "@/core/spawn/services/spawn-conversion.service";
import { mockInjectedService, mockToolScope } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";

const RESULT: SpawnConversionResult = { operation: "pack", destination: "C:\\out\\all.spawn", outcome: "completed" };

function convert(source: string, destination: string): SpawnConvertRequest {
  return { source, destination, isForced: false };
}

describe("SpawnConversionService", () => {
  beforeEach(() => mockIpcCommands({}));

  it.each([
    ["pack", EXraySpawnCommand.PACK_FILE],
    ["unpack", EXraySpawnCommand.UNPACK_FILE],
  ] as const)("runs %s with a job identity and progress channel", async (operation, command) => {
    const result: SpawnConversionResult = { ...RESULT, operation };

    mockIpcCommands({ [command]: result });

    const { service, container } = mockInjectedService(SpawnConversionService);
    const notices: Array<unknown> = [];

    container.get(EventBus).subscribe(EMIT_NOTIFICATION_EVENT, (event) => notices.push(event.payload));

    await service[operation]({ source: "C:\\source", destination: RESULT.destination, isForced: true });

    expect(mockInvoke).toHaveBeenCalledWith(command, {
      request: { source: "C:\\source", destination: RESULT.destination, isForced: true },
      jobId: expect.any(String),
      progress: expect.anything(),
    });
    expect(service.operation.result).toEqual(result);
    expect(service.operation.isRunning).toBe(false);
    expect(notices).toHaveLength(1);
  });

  it("ignores repeated and opposite actions while the shared flow is running", async () => {
    const response = deferred<SpawnConversionResult>();

    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: () => response.promise });

    const { service } = mockInjectedService(SpawnConversionService);
    const first = service.pack(convert("source", "output"));
    const repeated = service.pack(convert("other", "other-output"));
    const opposite = service.unpack(convert("output", "chunks"));

    expect(service.operation.isRunning).toBe(true);
    expect([
      ...listMockInvokeCalls(EXraySpawnCommand.PACK_FILE),
      ...listMockInvokeCalls(EXraySpawnCommand.UNPACK_FILE),
    ]).toHaveLength(1);

    response.resolve(RESULT);
    await Promise.all([first, repeated, opposite]);

    expect(service.operation.result).toEqual(RESULT);
  });

  it("also refuses a conversion in a new tool scope while the root jobs service tracks one", async () => {
    const response = deferred<SpawnConversionResult>();

    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: () => response.promise });

    const { service, container } = mockInjectedService(SpawnConversionService);
    const nextTool: SpawnConversionService = new Container({
      bindings: [...mockToolScope("xray-spawn-packer"), SpawnConversionService],
      parent: container,
    }).get(SpawnConversionService);
    const running = service.pack(convert("source", "output"));

    await nextTool.unpack(convert("output", "chunks"));

    expect(nextTool.operation.isRunning).toBe(true);
    expect(mockInvoke).not.toHaveBeenCalledWith(EXraySpawnCommand.UNPACK_FILE, expect.anything());

    response.resolve(RESULT);
    await running;
  });

  it("keeps a cancelled job exclusive until the backend settles and reports completed writes as success", async () => {
    const response = deferred<SpawnConversionResult>();

    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: () => response.promise });

    const { service, container } = mockInjectedService(SpawnConversionService);
    const notices: Array<unknown> = [];

    container.get(EventBus).subscribe(EMIT_NOTIFICATION_EVENT, (event) => notices.push(event.payload));

    const running = service.pack(convert("source", "output"));
    const id = service.operation.job?.id;

    service.operation.cancel();

    expect(service.operation.isRunning).toBe(true);
    expect(mockInvoke).toHaveBeenCalledWith(EJobsCommand.CANCEL, { id });

    response.resolve(RESULT);
    await running;

    expect(notices).toEqual([expect.objectContaining({ severity: ENotificationSeverity.SUCCESS })]);
  });

  it("adopts running work after reload and publishes its retained result", async () => {
    const { service, container } = mockInjectedService(SpawnConversionService);

    await container.provision();

    const jobs = container.get(JobsService);

    jobs.jobs = [
      {
        id: "adopted",
        kind: XRAY_SPAWN_JOB_UNPACK,
        progress: null,
        request: null,
        isCancelRequested: false,
        isAdopted: true,
      },
    ];

    await service.pack(convert("source", "output"));

    expect(service.operation.isRunning).toBe(true);
    expect(mockInvoke).not.toHaveBeenCalledWith(EXraySpawnCommand.PACK_FILE, expect.anything());

    jobs.jobs = [];
    container.get(EventBus).emit<IJobSettledPayload>(JOB_SETTLED_EVENT, {
      id: "adopted",
      kind: XRAY_SPAWN_JOB_UNPACK,
      outcome: "completed",
      error: null,
      result: { ...RESULT, operation: "unpack" },
    });

    expect(service.operation.result?.operation).toBe("unpack");

    container.deprovision();
    container.unbindAll();
  });

  it("normalizes backend failures and permits a later retry", async () => {
    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: () => Promise.reject("Spawn output is busy") });

    const { service } = mockInjectedService(SpawnConversionService);

    await service.pack(convert("source", "output"));

    expect(service.operation.error).toBe("Spawn output is busy");
    expect(service.operation.isRunning).toBe(false);

    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: RESULT });
    await service.pack(convert("source", "output"));

    expect(service.operation.error).toBeNull();
    expect(service.operation.result).toEqual(RESULT);
  });

  it("reports accepted cancellation without claiming output was written", async () => {
    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: { ...RESULT, outcome: "cancelled" } });

    const { service, container } = mockInjectedService(SpawnConversionService);
    const notices: Array<unknown> = [];

    container.get(EventBus).subscribe(EMIT_NOTIFICATION_EVENT, (event) => notices.push(event.payload));
    await service.pack(convert("source", "output"));

    expect(service.operation.result?.outcome).toBe("cancelled");
    expect(notices).toEqual([
      expect.objectContaining({
        severity: ENotificationSeverity.INFO,
        details: "Stopped before writing. Output was left unchanged.",
      }),
    ]);
  });

  it("stops publishing after deactivation while the job continues and notifies once", async () => {
    const response = deferred<SpawnConversionResult>();

    mockIpcCommands({ [EXraySpawnCommand.PACK_FILE]: () => response.promise });

    const { service, container } = mockInjectedService(SpawnConversionService);
    const jobs = container.get(JobsService);
    const notices: Array<unknown> = [];

    container.get(EventBus).subscribe(EMIT_NOTIFICATION_EVENT, (event) => notices.push(event.payload));

    const running = service.pack(convert("source", "output"));

    // Leaving the tool unbinds its services and releases its scope.
    container.unbind(SpawnConversionService);
    container.get(SessionScopeService).release();

    expect(jobs.jobs).toHaveLength(1);

    response.resolve(RESULT);
    await running;
    await response.promise;

    expect(service.operation.result).toBeNull();
    expect(jobs.jobs).toHaveLength(0);
    expect(notices).toHaveLength(1);
  });
});
