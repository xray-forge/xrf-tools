import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, waitFor } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { EExternsCommand } from "@xrf/ipc/commands/externs";
import { mockInvoke, mockIpcCommands } from "@xrf/ipc/testing";
import { ExternSourceContent } from "@xrf/ipc/types/xrf-externs";
import { Nullable } from "@xrf/types";

import { mockSessionResponse, mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockExportsProject } from "@/tools/exports-explorer/fixtures/exports.mocks";
import { ExportsService } from "@/tools/exports-explorer/services/exports.service";

import { ExportSourceView } from "./ExportSourceView";

function mockSource(name: string, content: string, line: number = 18): ExternSourceContent {
  return { name, path: "effects/sound.ts", line, endLine: line + 2, content };
}

async function renderSource(name: string) {
  const container = mockContainer([ExportsService]);

  // The tool shows this view only while a project is open.
  await container.get(ExportsService).onProvision();

  return renderWithProviders(<ExportSourceView name={name} />, { container });
}

describe("ExportSourceView", () => {
  beforeEach(() => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: mockSource("xr_effects.play", 'extern("xr_effects.play", () => {});'),
    });
  });

  it("renders the body of the declaration it was asked for", async () => {
    const { findByLabelText } = await renderSource("xr_effects.play");

    expect(await findByLabelText("Source of xr_effects.play")).toHaveTextContent('extern("xr_effects.play", () => {})');
  });

  it("numbers lines from where the declaration starts in its file", async () => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: mockSource("play", "line one\nline two\nline three", 18),
    });

    const { findByLabelText } = await renderSource("play");
    const gutter: Nullable<Element> = (await findByLabelText("Source of play")).querySelector("pre");

    // The gutter numbers an excerpt by its lines in the file.
    expect(gutter?.textContent).toBe("18\n19\n20");
  });

  it("reports a failed read and retries the same declaration", async () => {
    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: () => {
        throw new Error("declaration file is gone");
      },
    });

    const { findByRole, getByRole, findByLabelText, queryByRole } = await renderSource("play");

    expect(await findByRole("alert")).toHaveTextContent("declaration file is gone");

    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: mockSource("play", "restored source"),
    });

    await userEvent.click(getByRole("button", { name: "Retry" }));

    expect(await findByLabelText("Source of play")).toHaveTextContent("restored source");
    expect(queryByRole("alert")).not.toBeInTheDocument();
    expect(mockInvoke.mock.calls.filter(([command]) => command === EExternsCommand.GET_SOURCE)).toEqual([
      [EExternsCommand.GET_SOURCE, { name: "play", sessionId: "fixture-session" }],
      [EExternsCommand.GET_SOURCE, { name: "play", sessionId: "fixture-session" }],
    ]);
  });

  it("reads the source again once the project is refreshed, which may have moved it", async () => {
    const container = mockContainer([ExportsService]);
    const service: ExportsService = container.get(ExportsService);

    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: mockSource("play", "first source"),
    });
    await service.onProvision();

    const { findByLabelText } = renderWithProviders(<ExportSourceView name={"play"} />, { container });

    expect(await findByLabelText("Source of play")).toHaveTextContent("first source");

    mockIpcCommands({
      [EExternsCommand.OPEN_PROJECT]: mockSessionResponse(() => mockExportsProject()),
      [EExternsCommand.CLOSE_PROJECT]: undefined,
      [EExternsCommand.GET_SOURCE]: mockSource("play", "edited source"),
    });

    await act(async () => {
      await service.refresh();
    });

    expect(await findByLabelText("Source of play")).toHaveTextContent("edited source");
    expect(mockInvoke).toHaveBeenLastCalledWith(EExternsCommand.GET_SOURCE, {
      name: "play",
      sessionId: service.project.sessionId,
    });
  });

  it("ignores a read abandoned by a newer selection", async () => {
    // Reads may answer out of order, and a late one must not replace the source shown.
    const pending: Record<string, (value: ExternSourceContent) => void> = {};

    mockIpcCommands({
      [EExternsCommand.RESTORE_PROJECT]: mockSessionSnapshot(mockExportsProject()),
      [EExternsCommand.GET_SOURCE]: (parameters?: Record<string, unknown>) =>
        new Promise<ExternSourceContent>((resolve) => {
          pending[parameters?.name as string] = resolve;
        }),
    });

    const { rerender, findByLabelText } = await renderSource("first");

    rerender(
      <>
        <ExportSourceView name={"second"} />
      </>
    );

    pending.second(mockSource("second", "body of second"));

    // Colouring splits the body across spans, so the container is checked, not the text.
    expect(await findByLabelText("Source of second")).toHaveTextContent("body of second");

    await act(async () => pending.first(mockSource("first", "body of first")));

    await waitFor(() => expect(findByLabelText("Source of second")).resolves.toBeInTheDocument());
    expect(await findByLabelText("Source of second")).not.toHaveTextContent("body of first");
  });
});
