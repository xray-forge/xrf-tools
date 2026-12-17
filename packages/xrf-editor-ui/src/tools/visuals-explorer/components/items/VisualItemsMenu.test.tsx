import { beforeEach, describe, expect, it } from "@jest/globals";
import { act, fireEvent, RenderResult, waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EAssetsCommand } from "@xrf/ipc/commands/assets";
import { ESpriteEquipmentCommand } from "@xrf/ipc/commands/sprite-equipment";
import { EVisualsCommand } from "@xrf/ipc/commands/visuals";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { EquipmentSpriteMetadata } from "@xrf/ipc/types/xrf-editor-sprite-equipment";
import { EEquipmentItemKind } from "@xrf/ipc/types/xrf-sprite";
import { XrayRoots } from "@xrf/ipc/types/xrf-vfs";

import { createRoots } from "@/core/assets/lib/roots";
import { mockEquipmentSprite, mockEquipmentSpriteMetadata } from "@/core/sprite-equipment/fixtures/sprite.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { renderWithProviders } from "@/fixtures/utils/render";
import { mockVisualIconContainer } from "@/tools/visuals-explorer/fixtures/visual-icon.mocks";
import { VisualsBrowseService } from "@/tools/visuals-explorer/services/visuals-browse";

import { VisualItemsMenu } from "./VisualItemsMenu";

const AK74: string = "meshes\\wpn\\wpn_ak74.ogf";

const METADATA: EquipmentSpriteMetadata = mockEquipmentSpriteMetadata({
  sprites: [mockEquipmentSprite("wpn_ak74", { h: 2, kind: EEquipmentItemKind.WEAPON, visual: AK74, w: 5 })],
});

/** Renders the menu over a folder already browsed, with what its configs answer. */
async function renderMenu(
  answer: () => EquipmentSpriteMetadata
): Promise<{ container: Container; opens: Array<unknown>; render: RenderResult }> {
  const opens: Array<unknown> = [];

  mockIpcCommands({
    [EAssetsCommand.LIST_ASSETS]: [
      { container: { kind: "directory", relativePath: AK74, root: "C:\\gamedata" }, logicalPath: AK74 },
    ],
    [ESpriteEquipmentCommand.CLOSE_SPRITE]: undefined,
    [ESpriteEquipmentCommand.OPEN_SPRITE]: mockSessionResponse((parameters?: Record<string, unknown>) => {
      opens.push(parameters?.request);

      return answer();
    }),
    [EVisualsCommand.OPEN_BROWSE]: mockSessionResponse(({ roots }: { roots: XrayRoots }) => roots),
  });

  const container: Container = mockVisualIconContainer();

  await container.get(VisualsBrowseService).open("C:\\gamedata");

  return { container, opens, render: renderWithProviders(<VisualItemsMenu />, { container }) };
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

  it("reads the browsed folder's configs and sheet once, and lists its items by kind", async () => {
    const { opens, render } = await renderMenu(() => METADATA);

    fireEvent.doubleClick(await render.findByText("Weapons"));

    expect(await render.findByText("wpn_ak74")).toBeInTheDocument();

    render.unmount();

    expect(opens).toHaveLength(1);
    expect(opens[0]).toMatchObject({
      config: { kind: "asset", logicalPath: "configs\\system.ltx" },
      roots: createRoots(["C:\\gamedata"]),
      sheet: { kind: "asset", reference: "ui\\ui_icon_equipment" },
    });
  });

  it("says where the configs could come from when the folder has none", async () => {
    const { render } = await renderMenu(() => mockEquipmentSpriteMetadata({ configError: "system.ltx is not there" }));

    await waitFor(() => expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("Also search in"));
    expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("system.ltx is not there");
  });

  it("reads again after a failure once the panel is shown again", async () => {
    const { container, opens, render } = await renderMenu(() => {
      throw new Error("no sheet");
    });

    await waitFor(() => expect(render.getByTestId("editor-panel-empty")).toHaveTextContent("no sheet"));
    render.unmount();

    await act(async () => void renderWithProviders(<VisualItemsMenu />, { container }));

    expect(opens).toHaveLength(2);
  });
});
