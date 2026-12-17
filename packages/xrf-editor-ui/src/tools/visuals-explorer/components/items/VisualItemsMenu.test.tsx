import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult, waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EAssetsCommand } from "@xrf/ipc/commands/assets";
import { EItemsCommand } from "@xrf/ipc/commands/items";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { ItemList } from "@xrf/ipc/types/xrf-editor-items";
import { EItemCategory, EItemIconSource } from "@xrf/ipc/types/xrf-item";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";

import { createRoots } from "@/core/assets/lib/roots";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { mockItem, mockItemList } from "@/tools/visuals-explorer/fixtures/visual-items.mocks";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

import { VisualItemsMenu } from "./VisualItemsMenu";

const AK74: string = "meshes\\wpn\\wpn_ak74.ogf";

const LIST: ItemList = mockItemList([
  mockItem("wpn_ak74", { category: EItemCategory.RIFLES, visual: AK74 }),
  mockItem("wpn_ak74u", {
    category: EItemCategory.RIFLES,
    icon: {
      cells: { columns: 3, rows: 1 },
      source: { kind: EItemIconSource.RENDERED, texture: "textures\\ui\\item_icons\\wpn_ak74u.dds" },
    },
    visual: AK74,
  }),
]);

async function renderMenu(
  answer: () => ItemList
): Promise<{ container: Container; asked: Array<unknown>; render: RenderResult }> {
  const asked: Array<unknown> = [];

  mockIpcCommands({
    [EAssetsCommand.LIST_ASSETS]: [
      { container: { kind: "directory", relativePath: AK74, root: "C:\\gamedata" }, logicalPath: AK74 },
    ],
    [EItemsCommand.LIST_ITEMS]: (parameters?: Record<string, unknown>) => {
      asked.push(parameters?.roots);

      return answer();
    },
    [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
  });

  const container: Container = mockVisualIconContainer();

  await container.get(VisualsBrowseService).open("C:\\gamedata");

  return { container, asked, render: renderWithProviders(<VisualItemsMenu />, { container }) };
}

describe("VisualItemsMenu", () => {
  beforeEach(() => {
    localStorage.clear();
    resetMockInvoke();
  });

  it("asks for a folder with none open", () => {
    const render: RenderResult = renderWithProviders(<VisualItemsMenu />, { container: mockVisualIconContainer() });

    expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("No folder open");
  });

  it("reads the browsed folder's configs once, and lists its items by category", async () => {
    const { asked, render } = await renderMenu(() => LIST);

    fireEvent.doubleClick(await render.findByText("Rifles"));

    expect(await render.findByText("wpn_ak74")).toBeInTheDocument();

    render.unmount();

    expect(asked).toHaveLength(1);
    expect(asked[0]).toEqual(createRoots(["C:\\gamedata"]));
  });

  it("says where the configs could come from when the folder has none", async () => {
    const { render } = await renderMenu(() => {
      throw new Error("system.ltx is not there");
    });

    await waitFor(() => expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("Also search in"));
    expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("system.ltx is not there");
  });

  it("reads again after a failure once the panel is shown again", async () => {
    const { container, asked, render } = await renderMenu(() => {
      throw new Error("no configs");
    });

    await waitFor(() => expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("no configs"));
    render.unmount();

    await act(async () => void renderWithProviders(<VisualItemsMenu />, { container }));

    expect(asked).toHaveLength(2);
  });
});
