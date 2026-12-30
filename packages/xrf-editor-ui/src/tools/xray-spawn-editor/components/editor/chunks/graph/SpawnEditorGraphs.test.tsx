import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, RenderResult } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { EXraySpawnCommand } from "@xrf/ipc/commands/xray-spawn";
import { IpcCommandAnswer, listMockInvokeCalls, mockIpcCommands } from "@xrf/ipc/testing";
import { SpawnGraphsChunk } from "@xrf/ipc/types/xray-spawn";
import { ESpawnChunkKind, SpawnChunk } from "@xrf/ipc/types/xrf-editor-xray-spawn";

import { mockSessionRead, mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { deferred } from "@/fixtures/utils/promise";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockSpawnFile, mockSpawnSession } from "@/tools/xray-spawn-editor/fixtures/spawn.mocks";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

import { SpawnEditorGraphs } from "./SpawnEditorGraphs";

const GRAPHS: SpawnChunk = { kind: ESpawnChunkKind.GRAPHS, ...mockSpawnFile().graphs };

async function renderGraphs(
  route: string,
  read: IpcCommandAnswer<EXraySpawnCommand.READ_CHUNK> = mockSessionRead(GRAPHS)
): Promise<RenderResult> {
  mockIpcCommands({
    [EXraySpawnCommand.OPEN_FILE]: mockSessionResponse(mockSpawnSession()),
    [EXraySpawnCommand.READ_CHUNK]: read,
  });

  const { container, service } = mockInjectedService(SpawnEditorService);

  await service.open("C:\\game\\all.spawn");

  return act(async () => renderWithProviders(<SpawnEditorGraphs />, { container, route }));
}

describe("SpawnEditorGraphs", () => {
  beforeEach(() => mockIpcCommands({}));

  it("reads the graphs once shown and opens on the table the route names", async () => {
    const { findByTestId } = await renderGraphs("/xray-spawn-editor/graph/levels");

    expect(await findByTestId("spawn-editor-graph-levels-table")).toBeInTheDocument();
    expect(listMockInvokeCalls(EXraySpawnCommand.READ_CHUNK)).toEqual([
      { sessionId: expect.any(String), chunk: ESpawnChunkKind.GRAPHS },
    ]);
  });

  it("opens on the graph header when the route names no table", async () => {
    const { findByTestId } = await renderGraphs("/xray-spawn-editor/graph");

    expect(await findByTestId("spawn-editor-graph-header-table")).toBeInTheDocument();
  });

  it("shows the table of the tab picked, and that one alone", async () => {
    const { findByTestId, getByRole, queryByTestId } = await renderGraphs("/xray-spawn-editor/graph/levels");

    await findByTestId("spawn-editor-graph-levels-table");
    await userEvent.click(getByRole("tab", { name: "Cross tables" }));

    expect(await findByTestId("spawn-editor-graph-cross-table")).toBeInTheDocument();
    expect(queryByTestId("spawn-editor-graph-levels-table")).not.toBeInTheDocument();
  });

  it("names the pending read while the graphs are on their way", async () => {
    const answer = deferred<SpawnGraphsChunk>();
    const { getByRole } = await renderGraphs(
      "/xray-spawn-editor/graph",
      mockSessionRead(async () => ({ kind: ESpawnChunkKind.GRAPHS, ...(await answer.promise) }) as SpawnChunk)
    );

    expect(getByRole("status")).toHaveTextContent("Reading spawn chunk…");

    await act(async () => answer.resolve(mockSpawnFile().graphs));
  });

  it("offers to read a chunk again after a failed read, and shows it once the retry succeeds", async () => {
    const { findByRole, findByTestId, getByRole } = await renderGraphs("/xray-spawn-editor/graph", () => {
      throw new Error("graph chunk is truncated");
    });

    expect(await findByRole("alert")).toHaveTextContent("Could not read this chunk");
    expect(getByRole("alert")).toHaveTextContent("graph chunk is truncated");

    mockIpcCommands({ [EXraySpawnCommand.READ_CHUNK]: mockSessionRead(GRAPHS) });
    await userEvent.click(getByRole("button", { name: "Retry" }));

    expect(await findByTestId("spawn-editor-graph-header-table")).toBeInTheDocument();
    expect(listMockInvokeCalls(EXraySpawnCommand.READ_CHUNK)).toHaveLength(2);
  });
});
