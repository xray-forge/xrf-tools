import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { flowResult } from "@wirestate/mobx";
import { cancelFlow } from "@xrf/flow";
import { EXraySpawnCommand } from "@xrf/ipc/commands/xray-spawn";
import { IpcCommandAnswer, mockInvoke, mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { SpawnGraphsChunk } from "@xrf/ipc/types/xray-spawn";
import { ESpawnChunkKind, SpawnChunk, SpawnSessionDescriptor } from "@xrf/ipc/types/xrf-editor-xray-spawn";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";

import { mockSessionResponse, mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";
import { mockSpawnFile, mockSpawnSession } from "@/tools/xray-spawn-editor/fixtures/spawn.mocks";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

function answerGraphs(
  read: () => SpawnGraphsChunk | Promise<SpawnGraphsChunk>
): IpcCommandAnswer<EXraySpawnCommand.READ_CHUNK> {
  return async (args) =>
    mockSessionSnapshot<SpawnChunk>({ kind: ESpawnChunkKind.GRAPHS, ...(await read()) }, args.sessionId);
}

async function mockOpenedService() {
  const { service } = mockInjectedService(SpawnEditorService);
  const session = mockSpawnSession();

  mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(session) });
  await service.open(session.path);

  return { service, session };
}

describe("SpawnEditorService sessions", () => {
  beforeEach(() => {
    resetMockInvoke();
    mockInvoke.mockClear();
  });

  it("restores one coherent descriptor without eagerly reading chunks", async () => {
    const { service } = mockInjectedService(SpawnEditorService);
    const session = mockSpawnSession();

    expect(service.chunks.header.value).toBeNull();
    await service.loadGraphs();
    expect(mockInvoke).not.toHaveBeenCalled();

    mockIpcCommands({ [EXraySpawnCommand.RESTORE_FILE]: mockSessionSnapshot(session, "restored") });
    await service.onProvision();

    expect(mockInvoke.mock.calls).toEqual([[EXraySpawnCommand.RESTORE_FILE, { tool: "shell" }]]);
    expect(service.sessionId).toBe("restored");
    expect(service.chunks.header.value).toEqual(session.header);
    expect(service.path).toBe(session.path);
    expect(service.chunks.graphs.value).toBeNull();
    expect(service.file.isRestored).toBe(true);
  });

  it.each([
    [ESpawnChunkKind.ALIFE_SPAWN, "loadAlifeSpawn"],
    [ESpawnChunkKind.ARTEFACT_SPAWN, "loadArtefactSpawn"],
    [ESpawnChunkKind.PATROLS, "loadPatrols"],
    [ESpawnChunkKind.GRAPHS, "loadGraphs"],
  ] as const)("caches the addressed %s chunk", async (kind, load) => {
    const { service } = await mockOpenedService();
    const chunk = { kind, ...mockSpawnFile()[kind] } as SpawnChunk;
    const read = jest.fn((args?: Record<string, unknown>) => mockSessionSnapshot(chunk, String(args?.sessionId)));

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: read });
    await service[load]();
    await service[load]();

    expect(read).toHaveBeenCalledTimes(1);
    expect(mockInvoke).toHaveBeenCalledWith(EXraySpawnCommand.READ_CHUNK, {
      sessionId: service.sessionId,
      chunk: kind,
    });
    expect(service.chunks[kind].value).toEqual(chunk);
  });

  it("refuses a chunk of another kind than it asked for", async () => {
    const { service } = await mockOpenedService();

    mockIpcCommands({
      [EXraySpawnCommand.READ_CHUNK]: mockSessionSnapshot<SpawnChunk>({
        kind: ESpawnChunkKind.PATROLS,
        ...mockSpawnFile().patrols,
      }),
    });
    await service.loadGraphs();

    expect(service.chunks.graphs.value).toBeNull();
    expect(service.chunks.graphs.error?.message).toBe("Asked for the graphs chunk, read the patrols chunk");
  });

  it("joins a pending read and retries after failure", async () => {
    const { service } = await mockOpenedService();
    const error = new Error("cannot read graphs");

    mockIpcCommands({
      [EXraySpawnCommand.READ_CHUNK]: () => {
        throw error;
      },
    });
    await service.loadGraphs();
    expect(service.chunks.graphs.error).toBe(error);

    const answer = deferred<SpawnGraphsChunk>();
    const read = jest.fn(answerGraphs(() => answer.promise));

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: read });

    const first = flowResult(service.loadGraphs());
    const second = flowResult(service.loadGraphs());

    expect(service.chunks.graphs.isLoading).toBe(true);
    expect(service.chunks.graphs.error).toBeNull();
    expect(read).toHaveBeenCalledTimes(1);
    answer.resolve(mockSpawnFile().graphs);
    await Promise.all([first, second]);
    expect(service.chunks.graphs.value).toEqual({ kind: ESpawnChunkKind.GRAPHS, ...mockSpawnFile().graphs });
    expect(service.chunks.graphs.isLoading).toBe(false);
  });

  it("keeps the committed file and caches after a failed replacement", async () => {
    const { service, session } = await mockOpenedService();
    const answer = deferred<SessionSnapshot<SpawnSessionDescriptor>>();
    const graphs = mockSpawnFile().graphs;

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: answerGraphs(() => graphs) });
    await service.loadGraphs();
    service.selectRow("graphs", 1, { name: "selection" });

    const cached = service.chunks.graphs.value;
    const selection = service.selectedRow;

    mockIpcCommands({
      [EXraySpawnCommand.OPEN_FILE]: () => answer.promise,
      [EXraySpawnCommand.RESTORE_FILE]: mockSessionSnapshot(session),
    });

    const opening = flowResult(service.open("broken.spawn"));

    expect(service.isOpening).toBe(true);
    expect(service.isBusy).toBe(true);
    expect(service.path).toBe(session.path);
    expect(service.chunks.graphs.value).toBe(cached);

    answer.reject(new Error("corrupt file"));
    await opening;
    expect(service.isOpening).toBe(false);
    expect(service.isOpen).toBe(true);
    expect(service.chunks.header.value).toEqual(session.header);
    expect(service.chunks.graphs.value).toBe(cached);
    expect(service.selectedRow).toBe(selection);
  });

  it("ignores an older open that finishes after its replacement", async () => {
    const { service } = await mockOpenedService();
    const older = deferred<SessionSnapshot<SpawnSessionDescriptor>>();
    const latest = mockSpawnSession({ path: "latest.spawn" });

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: () => older.promise });

    const oldOpen = flowResult(service.open("old.spawn"));

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(latest) });

    await service.open(latest.path);

    older.resolve(mockSessionSnapshot(mockSpawnSession({ path: "old.spawn" }), "old"));

    await oldOpen;

    expect(service.path).toBe(latest.path);
    expect(service.isOpening).toBe(false);
  });

  it("retains the previous document when a replacement fails and a superseded open answers late", async () => {
    const { service, session } = await mockOpenedService();
    const older = deferred<SessionSnapshot<SpawnSessionDescriptor>>();
    const committed = mockSessionSnapshot(mockSpawnSession({ path: "committed.spawn" }), "committed");

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: () => older.promise });

    const oldOpen = flowResult(service.open(committed.value.path));

    mockIpcCommands({
      [EXraySpawnCommand.OPEN_FILE]: () => {
        throw new Error("later open failed");
      },
      [EXraySpawnCommand.RESTORE_FILE]: committed,
    });

    await service.open("broken.spawn");

    older.resolve(committed);
    await oldOpen;

    expect(service.path).toBe(session.path);
  });

  it("keeps close authoritative over a pending open", async () => {
    const { service } = await mockOpenedService();
    const answer = deferred<SessionSnapshot<SpawnSessionDescriptor>>();

    mockIpcCommands({ [EXraySpawnCommand.OPEN_FILE]: () => answer.promise });

    const opening = flowResult(service.open("late.spawn"));

    await service.close();
    answer.resolve(mockSessionSnapshot(mockSpawnSession()));
    await opening;
    expect(service.isOpen).toBe(false);
    expect(service.path).toBeNull();
    expect(service.chunks.header.value).toBeNull();
    expect(service.isOpening).toBe(false);
  });

  it("keeps a cancelled read retryable and ignores its late result", async () => {
    const { service } = await mockOpenedService();
    const answer = deferred<SpawnGraphsChunk>();

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: answerGraphs(() => answer.promise) });

    const reading = flowResult(service.loadGraphs());

    cancelFlow(service, "loadGraphs");
    await reading;
    expect(service.chunks.graphs.value).toBeNull();

    const graphs = mockSpawnFile().graphs;

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: answerGraphs(() => graphs) });
    await service.loadGraphs();
    answer.resolve(mockSpawnFile({ graphs: { ...graphs, levels: [] } }).graphs);
    await answer.promise;
    expect(service.chunks.graphs.value).toEqual({ kind: ESpawnChunkKind.GRAPHS, ...graphs });
  });

  it.each(["replace", "close"] as const)("discards a pending chunk after %s", async (action) => {
    const { service } = await mockOpenedService();
    const answer = deferred<SpawnGraphsChunk>();

    mockIpcCommands({
      [EXraySpawnCommand.READ_CHUNK]: answerGraphs(() => answer.promise),
      [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession({ path: "replacement.spawn" })),
    });

    const reading = flowResult(service.loadGraphs());

    if (action === "replace") {
      await service.open("replacement.spawn");
    } else {
      await service.close();
    }

    answer.resolve(mockSpawnFile().graphs);
    await reading;
    expect(service.chunks.graphs.value).toBeNull();
  });
});
