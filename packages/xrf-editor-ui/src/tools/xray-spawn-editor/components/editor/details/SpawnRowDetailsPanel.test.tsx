import { describe, expect, it } from "@jest/globals";
import { act, RenderResult } from "@testing-library/react";
import { AnyObject } from "@xrf/types";

import { mockInjectedService } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockAlifeObject } from "@/tools/xray-spawn-editor/fixtures/spawn.mocks";
import { SpawnEditorService } from "@/tools/xray-spawn-editor/services/spawn-editor.service";

import { SpawnRowDetailsPanel } from "./SpawnRowDetailsPanel";

interface IPanelRender {
  render: RenderResult;
  service: SpawnEditorService;
}

/**
 * Asynchronous, because the service's restore settles after the first paint.
 */
async function renderPanel(selected?: AnyObject): Promise<IPanelRender> {
  const { container, service } = mockInjectedService(SpawnEditorService);
  const render: RenderResult = await act(async () => renderWithProviders(<SpawnRowDetailsPanel />, { container }));

  // Selected after the restore, which finds no open file and drops any earlier selection.
  if (selected) {
    act(() => service.selectRow("Alife object", 0, selected));
  }

  return { render, service };
}

describe("SpawnRowDetailsPanel", () => {
  it("asks for a selection rather than showing an empty frame", async () => {
    const { render }: IPanelRender = await renderPanel();

    expect(render.getByText("Nothing selected")).toBeInTheDocument();
  });

  it("names what kind of row is showing", async () => {
    const { render }: IPanelRender = await renderPanel(mockAlifeObject());

    expect(render.getByText("Alife object")).toBeInTheDocument();
  });

  it("shows the fields the table columns deliberately leave out", async () => {
    const { render }: IPanelRender = await renderPanel(mockAlifeObject());

    // The tables have no columns for `inherited` and `clientData`.
    expect(render.getByText("inherited")).toBeInTheDocument();
    expect(render.getByText("clientData")).toBeInTheDocument();
  });

  it("renders a vector readably rather than as JSON", async () => {
    const { render }: IPanelRender = await renderPanel(mockAlifeObject());

    expect(render.getByText("x: 12.5, y: 1.25, z: -30")).toBeInTheDocument();
  });

  it("says an empty list is empty rather than printing nothing", async () => {
    const { render }: IPanelRender = await renderPanel(mockAlifeObject());

    // The fixture carries no client data.
    expect(render.getAllByText("empty")).toHaveLength(1);
  });

  it("drops the selection when the file it pointed into closes", async () => {
    const { render, service }: IPanelRender = await renderPanel(mockAlifeObject());

    await act(() => service.close());

    // A kept selection would show a row of a file that is no longer open.
    expect(render.getByText("Nothing selected")).toBeInTheDocument();
  });
});
